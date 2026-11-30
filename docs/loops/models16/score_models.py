# Original NotchLite scorer. SPDX-License-Identifier: Apache-2.0
"""Recompute model comparison from explicit private result and fixture files.
No audio, model, network, capture or app is started. Prints aggregates only.
"""
from pathlib import Path
import argparse
import json
import re
import statistics
import unicodedata


def tokens(text):
    return re.findall(r"[^\W_]+", unicodedata.normalize("NFKC", text).lower().replace("’", "'"), flags=re.UNICODE)


def word_edits(reference, hypothesis):
    left, right = tokens(reference), tokens(hypothesis)
    row = list(range(len(right) + 1))
    for index, word in enumerate(left, 1):
        current = [index]
        for other, value in enumerate(right, 1):
            current.append(min(row[other] + 1, current[-1] + 1, row[other - 1] + (word != value)))
        row = current
    return row[-1], len(left)


def term_hits(terms, text):
    words = tokens(text)
    return {term: any(any(words[index:index + len(alias)] == alias for index in range(len(words) - len(alias) + 1)) for alias in map(tokens, aliases)) for term, aliases in terms.items()}


def aggregate(results, manifest):
    fixtures = {item["id"]: item for item in manifest["fixtures"]}
    primary = [item for item in results if item["tag"] == "primary"]
    seen = set()
    for item in primary:
        identity = (item["model"], item["fixture"])
        assert identity not in seen, ("Duplicate primary pair", identity)
        seen.add(identity)
        fixture = fixtures[item["fixture"]]
        assert item["pcmSha256"] == fixture["pcmSha256"]
        assert (item["wordEdits"], item["referenceWords"]) == word_edits(fixture["reference"], item["transcript"])
        assert item["termHits"] == term_hits(fixture.get("terms", {}), item["transcript"])
        assert all(all(part["gpuVerified"].values()) for part in item["segments"])
    output = []
    for model in sorted({item["model"] for item in primary}):
        assert {item["fixture"] for item in primary if item["model"] == model} == set(fixtures)
        for group in sorted({item["group"] for item in primary}):
            rows = [item for item in primary if item["model"] == model and item["group"] == group]
            parts = [part for row in rows for part in row["segments"]]
            output.append({
                "model": model, "group": group, "clips": len(rows),
                "wordEdits": sum(row["wordEdits"] for row in rows),
                "referenceWords": sum(row["referenceWords"] for row in rows),
                "termsRetained": sum(sum(row["termHits"].values()) for row in rows),
                "termsExpected": sum(len(row["termHits"]) for row in rows),
                "segmentProcesses": len(parts),
                "nonemptyTextClips": sum(row["modeledFirstTextSeconds"] is not None for row in rows),
                "medianSegmentDecodeSeconds": statistics.median(part["elapsedSeconds"] for part in parts),
                "medianModeledFirstTextSeconds": statistics.median(row["modeledFirstTextSeconds"] for row in rows if row["modeledFirstTextSeconds"] is not None),
                "maxProcessWorkingSetMiB": max(part["peakWorkingSetMiB"] for part in parts),
                "maxSampledProcessPrivateMiB": max(part["maxSampledPrivateMiB"] for part in parts),
                "gpuModelAllocationMB": max(part["gpuModelAllocationMB"] for part in parts),
            })
    return output


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("results", type=Path)
    parser.add_argument("manifest", type=Path)
    arguments = parser.parse_args()
    rows = [json.loads(line) for line in arguments.results.read_text(encoding="utf-8").splitlines()]
    manifest = json.loads(arguments.manifest.read_text(encoding="utf-8"))
    print(json.dumps(aggregate(rows, manifest), indent=2))


if __name__ == "__main__":
    main()
