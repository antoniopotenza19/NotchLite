"""Guard the harness budget boundary and quality/report interpretation without services."""
import tempfile
import hashlib
import json
from pathlib import Path
import unittest
from unittest.mock import patch
import loop_bench as bench


class HarnessTests(unittest.TestCase):
    def test_manifest_ai_questions_match_fixed_compiled_source_inputs(self):
        source = (bench.ROOT / 'src/call_ai.rs').read_text(encoding='utf-8')
        data = bench.load_manifest()
        for suite, name in [('development', 'REVIEW_SHORT_QUESTION'), ('holdout', 'CODING_CPP_QUESTIONS')]:
            question = data['aiFixtures'][suite]['question']
            self.assertIn('const ' + name + ':&str=' + json.dumps(question) + ';', source)
            self.assertEqual(hashlib.sha256(question.encode()).hexdigest(), data['aiFixtures'][suite]['questionSha256'])

    def test_pinned_public_and_synthetic_fixtures_are_separate_and_valid(self):
        manifest = bench.load_manifest()
        suites = {name: {f['id'] for f in manifest['audioFixtures'] if f['suite'] == name}
                  for name in ('development', 'holdout')}
        self.assertTrue(suites['development'] and suites['holdout'])
        self.assertFalse(suites['development'] & suites['holdout'])
        self.assertEqual(manifest['maximumUsefulAiRequests'], 3)

    def test_negation_and_silence_are_not_hidden_by_aggregate_word_error(self):
        fixture = {'reference': "Don't invalidate iterators", 'terms': ['iterators'], 'negations': ["don't"]}
        result = bench.score(fixture, 'Invalidate iterators')
        self.assertFalse(result['negations']["don't"])
        self.assertGreater(result['wordErrorRate'], 0)
        silent = bench.score({'reference': '', 'unrelatedTerms': ['Codex']}, 'Codex')
        self.assertEqual(silent['unexpectedWordsOnSilence'], 1)
        self.assertTrue(silent['unrelatedGlossaryTerms']['Codex'])
        self.assertFalse(silent['semanticCorrectnessCertified'])

    def test_default_is_validation_only_and_never_starts_a_process(self):
        with tempfile.TemporaryDirectory() as temporary, patch.object(bench, 'invoke', side_effect=AssertionError('execution')):
            output = Path(temporary) / 'new'
            self.assertEqual(bench.main(['--output', str(output)]), 0)
            self.assertTrue((output / 'report.json').is_file())
            with self.assertRaises(FileExistsError):
                bench.main(['--output', str(output)])

    def test_ai_is_one_fixed_invocation_not_per_audio_fixture(self):
        with tempfile.TemporaryDirectory() as temporary:
            binary = Path(temporary) / 'fake.exe'
            binary.write_bytes(b'fixture only, never executed')
            result = {'passed': True, 'diagnostic': {'usefulRequests': 3, 'diagnosticPassed': True}}
            with patch.object(bench, 'invoke', return_value=result) as invoke:
                self.assertEqual(bench.main(['--output', str(Path(temporary)/'report'), '--binary', str(binary),
                                             '--suite', 'holdout', '--enable-ai']), 0)
                self.assertEqual(invoke.call_count, 1)
                self.assertEqual(invoke.call_args.args[1], ['--call-loop-check', 'holdout'])

    def test_invalid_unicode_glossary_fails_before_process_or_output_creation(self):
        for value in ('é' * 257, 'one\u2028two', 'one\u2029two', 'one\ntwo'):
            with tempfile.TemporaryDirectory() as temporary, patch.object(bench, 'invoke', side_effect=AssertionError('execution')):
                output = Path(temporary) / 'new'
                with self.assertRaises(SystemExit):
                    bench.main(['--output', str(output), '--vocabulary', value])
                self.assertFalse(output.exists())

    def test_report_rejects_an_over_budget_or_missing_counter(self):
        for count in (4, None):
            with tempfile.TemporaryDirectory() as temporary:
                binary = Path(temporary) / 'fake.exe'
                binary.write_bytes(b'not executable')
                result = {'passed': True, 'diagnostic': {'usefulRequests': count, 'diagnosticPassed': True}}
                with patch.object(bench, 'invoke', return_value=result):
                    self.assertEqual(bench.main(['--output', str(Path(temporary)/'report'), '--binary', str(binary),
                                                 '--enable-ai']), 1)

    def test_seed_reuse_probe_requires_explicit_ai_and_is_one_bounded_invocation(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary)/'no-execution'
            with self.assertRaises(SystemExit):
                bench.main(['--output', str(output), '--warm-ai'])
            self.assertFalse(output.exists())
            binary=Path(temporary)/'fake.exe';binary.write_bytes(b'not executable')
            result={'passed': True, 'diagnostic': {'usefulRequests': 2, 'diagnosticPassed': True}}
            with patch.object(bench,'invoke',return_value=result) as invoke:
                self.assertEqual(bench.main(['--output',str(output),'--binary',str(binary),'--enable-ai','--warm-ai']),0)
                self.assertEqual(invoke.call_count,1)
                self.assertEqual(invoke.call_args.args[1],['--call-loop-warm-check'])


if __name__ == '__main__':
    unittest.main()
