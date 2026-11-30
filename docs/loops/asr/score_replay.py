#!/usr/bin/env python3
# Original NotchLite tool. SPDX-License-Identifier: Apache-2.0
"""Aggregate a private replay JSONL; never emit transcripts or input paths.

Usage: python score_replay.py RESULTS.jsonl FIXTURES.json
FIXTURES has clips [{row_idx, reference}]. RESULTS has profile, clip, transcript,
word_edits, reference_words, first_text_at_sec, segments [{arrival_sec,elapsed_sec}].
The fixture references and replay rows remain private; stdout is aggregate only.
"""
import json
import re
import statistics
import sys
import unicodedata


def words(text):
    return re.findall(r"[^\W_]+", unicodedata.normalize("NFKC", text).lower().replace("’", "'"))


def distance(reference, hypothesis):
    row = list(range(len(hypothesis) + 1))
    for i, word in enumerate(reference, 1):
        next_row = [i]
        for j, other in enumerate(hypothesis, 1):
            next_row.append(min(row[j] + 1, next_row[-1] + 1, row[j - 1] + (word != other)))
        row = next_row
    return row[-1]


def replacements(segments):
    """Replay one active job and one latest pending job, immediate result polling.

    Recorded decode durations are replay inputs, not a real-time scheduler test.
    """
    active = False
    finished = 0.0
    pending = None
    replaced = 0
    for segment in segments:
        arrival = segment["arrival_sec"]
        while active and finished <= arrival:
            if pending is None:
                active = False
            else:
                finished += pending["elapsed_sec"]
                pending = None
        if active:
            replaced += pending is not None
            pending = segment
        else:
            active = True
            finished = arrival + segment["elapsed_sec"]
    return replaced


def main():
    with open(sys.argv[1], encoding="utf-8") as stream:
        rows = [json.loads(line) for line in stream if line.strip()]
    with open(sys.argv[2], encoding="utf-8") as stream:
        references = {str(clip["row_idx"]): words(clip["reference"]) for clip in json.load(stream)["clips"]}
    for row in rows:
        reference = references[row["clip"].rsplit("-", 1)[1]]
        assert distance(reference, words(row["transcript"])) == row["word_edits"]
        assert len(reference) == row["reference_words"]
    output = []
    for profile in sorted({row["profile"] for row in rows}):
        for group in ("natural", "opus-minus18"):
            selected = [row for row in rows if row["profile"] == profile and row["clip"].startswith(group + "-")]
            output.append(dict(profile=profile, group=group, clips=len(selected),
                edits=sum(row["word_edits"] for row in selected),
                reference_words=sum(row["reference_words"] for row in selected),
                median_modeled_first_text_seconds=round(statistics.median(row["first_text_at_sec"] for row in selected), 3),
                processes=sum(len(row["segments"]) for row in selected),
                modeled_pending_replacements=sum(replacements(row["segments"]) for row in selected)))
    print(json.dumps(output, indent=2))


if __name__ == "__main__":
    main()
