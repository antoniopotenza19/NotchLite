"""Audit the fixed native ASR replay from text-only evidence; never runs ASR or audio.
Use --shared-scorer to select the frozen score_models.py recorded by the manifest.
"""
from pathlib import Path
import argparse
import hashlib
import importlib.util
import json
import statistics


def aggregate(rows, manifest, scorer):
    fixtures = {row['id']: row for row in manifest['fixtures']}
    assert len(fixtures) == len(manifest['fixtures']), 'Duplicate fixture'
    assert {row['group'] for row in fixtures.values()} == {'natural-en', 'cpp-en'}
    seen = set()
    models = {row['model'] for row in rows}
    assert models == {'nemotron-en', 'parakeet-v3'}
    for row in rows:
        identity = row['model'], row['fixture']
        assert identity not in seen, ('Duplicate primary pair', identity)
        seen.add(identity)
        fixture = fixtures[row['fixture']]
        assert row['tag'] == 'primary' and row['language'] == 'en'
        assert row['group'] == fixture['group'] and row['pcmSha256'] == fixture['pcmSha256']
        assert (row['wordEdits'], row['referenceWords']) == scorer.word_edits(fixture['reference'], row['transcript'])
        assert row['termHits'] == scorer.term_hits(fixture.get('terms', {}), row['transcript'])
        assert len(row['segments']) == len(fixture['segments'])
        finish = 0.0
        first = None
        for part, expected in zip(row['segments'], fixture['segments']):
            for key in ['index', 'file', 'sha256', 'overlap', 'emitted_after_samples']:
                assert part[key] == expected[key], (identity, key)
            assert part['exit'] == 0 and all(part['gpuVerified'].values())
            assert part['elapsedSeconds'] > 0
            finish = max(finish, part['emitted_after_samples'] / 16000) + part['elapsedSeconds']
            assert abs(part['serialFinishSeconds'] - finish) < 1e-7
            if first is None and part['text']:
                first = finish
        assert first == row['modeledFirstTextSeconds']
        assert abs(row['sumSegmentWallSeconds'] - sum(part['elapsedSeconds'] for part in row['segments'])) < 1e-7
    for model in models:
        assert {row['fixture'] for row in rows if row['model'] == model} == set(fixtures)
    output = []
    for model in sorted(models):
        for group in sorted({item['group'] for item in fixtures.values()}):
            selected = [row for row in rows if row['model'] == model and row['group'] == group]
            parts = [part for row in selected for part in row['segments']]
            output.append({
                'model': model, 'group': group, 'clips': len(selected),
                'wordEdits': sum(row['wordEdits'] for row in selected),
                'referenceWords': sum(row['referenceWords'] for row in selected),
                'termsRetained': sum(sum(row['termHits'].values()) for row in selected),
                'termsExpected': sum(len(row['termHits']) for row in selected),
                'segmentProcesses': len(parts),
                'medianProcessSeconds': statistics.median(part['elapsedSeconds'] for part in parts),
                'medianClipProcessSumSeconds': statistics.median(row['sumSegmentWallSeconds'] for row in selected),
                'medianModeledFirstTextSeconds': statistics.median(row['modeledFirstTextSeconds'] for row in selected if row['modeledFirstTextSeconds'] is not None),
                'maxWorkingSetMiB': max(part['peakWorkingSetMiB'] for part in parts),
                'maxSampledPrivateMiB': max(part['maxSampledPrivateMiB'] for part in parts),
            })
    return output


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('results', type=Path)
    parser.add_argument('manifest', type=Path)
    parser.add_argument('--shared-scorer', type=Path, default=Path(__file__).with_name('score_models.py'))
    args = parser.parse_args()
    manifest = json.loads(args.manifest.read_text(encoding='utf-8'))
    assert hashlib.sha256(args.shared_scorer.read_bytes()).hexdigest() == manifest['scorerSha256'], 'Scorer source differs from frozen comparison'
    spec = importlib.util.spec_from_file_location('model_scorer', args.shared_scorer)
    scorer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(scorer)
    rows = [json.loads(line) for line in args.results.read_text(encoding='utf-8').splitlines()]
    print(json.dumps(aggregate(rows, manifest, scorer), indent=2))


if __name__ == '__main__':
    main()
