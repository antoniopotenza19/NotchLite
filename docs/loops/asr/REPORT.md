# ASR loop: preserve accuracy and expose waiting time

Date: 2026-11-30. Baseline: `e87d69f2fc859acfe4181b5934f7f96208d085d7`.

The tested shorter segmentation windows produced more word errors. Keep the
6-second maximum / 600-millisecond pause baseline. This loop adds bounded
timing metadata to the existing diagnostics: latest **submit → polled result**
time and cumulative replacements of a pending segment. It adds no model,
dependency, worker, capture, persistent audio or network activity.

This timer includes queue waiting, inference and the delay before the UI polls
the result. It excludes the audio accumulation before submission. It measures
the last result, including an empty result; it is not first-word latency. A
missing/pruned timestamp displays `—`, and Stop clears the metadata. At most
32 timestamps are retained, matching existing overlap bookkeeping. Replacement
counts saturate instead of overflowing.

## Fixed experiment

The fixture selection was fixed in iteration 13, before these trials: first
12 complete Italian FLEURS test rows lasting 4–8 seconds, at dataset mirror
`mteb/fleurs` revision `c170aa8edef91f66587fc80354e143dfcc7aaaa6`.
Rows: 4, 11, 25, 74, 84, 139, 154, 178, 191, 193, 195, 221. Total original
audio: 82.8 seconds, 159 reference words after normalization. Attribution:
Google FLEURS, CC BY 4.0. The first three clips also have a pre-existing
Opus 24 kbit/s / minus 18 dB transformation (41 reference words).

Each profile used the real Rust `Segmenter` and `merge` from the baseline
`call_session.rs`, driven in 100 ms PCM16/16 kHz frames and flushed with one
second of zeros. The standalone harness substituted only the cap and pause
constants; inner doc markers and checkout newlines were normalized for Rust
`include!`. External capture/STT/AI APIs in that harness panic if invoked.
Each emitted segment was decoded separately using the existing verified
Whisper.cpp 1.9.5-dev Vulkan runtime, GPU 0, Turbo Q5_0, no flash attention,
Italian, beam/best-of 5, suppress NST, max-context/audio-context 0, four
threads. Silero VAD remained 100 ms minimum speech, 300 ms silence, 160 ms
padding. Nonempty text required matching GPU allocation/backend/compute
startup evidence. Each process had a 30-second deadline.

| Cap / pause | Natural edits / words | Degraded edits / words | Natural modeled first text, median | Degraded modeled first text, median | Processes, all 15 clips |
|---|---:|---:|---:|---:|---:|
| **6 s / 600 ms (retained)** | **7 / 159** | **0 / 41** | 7.524 s | 4.765 s | 20 |
| 5 s / 600 ms | 12 / 159 | 0 / 41 | 7.197 s | 4.948 s | 24 |
| 4 s / 400 ms | 18 / 159 | 5 / 41 | 6.120 s | 4.301 s | 32 |
| 3 s / 400 ms | 18 / 159 | 5 / 41 | 5.142 s | 4.338 s | 36 |
| 6 s / 400 ms | 8 / 159 | 5 / 41 | 7.271 s | 4.385 s | 22 |

The combined baseline is 7/200 word edits (3.5% WER); candidates have
12/200, 23/200, 23/200 and 13/200 respectively. All four candidates were
rejected. More frequent decoding also started more processes, each loading
the model. The first-text medians are not a reason to accept the lost accuracy.

**Modeled first text is not measured live call latency.** It combines each
segment's sample-derived emission time with its measured subprocess decode
duration, serializing pending work, and chooses the first nonempty result.
It excludes live capture, rendering, scheduling jitter and AI response time.
A separate replay of one active job plus one latest pending job found zero
pending replacements for these clips. It assumes immediate result polling;
it does not prove the absence of drops during a long call or a stalled UI.
Profiles were run sequentially, not randomized or repeatedly timed. Runtime
timings can vary with temperature, GPU load and process startup.

## Reproduction and evidence

Private fixture manifests and raw replay rows stay outside Git. Run
`python docs/loops/asr/score_replay.py RESULTS.jsonl FIXTURES.json` to recompute
the word-edit counts and aggregates. Normalization is Unicode NFKC, lowercase,
curly-apostrophe replacement and Unicode word-token splitting on punctuation
and underscores. Word error uses ordinary word-level Levenshtein distance;
insertions, deletions and substitutions all cost one. The script checks every
stored count against the private reference and merged hypothesis before
printing aggregates only. It also replays the bounded pending-job policy.

Pinned SHA-256 values:

- CLI: `1ef8f16edf2f8df429e7e1d18c9af073f66d594813e9aae739e5bdf015a61985`
- Turbo Q5_0 model: `394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2`
- Silero VAD: `2aa269b785eeb53a82983a20501ddf7c1d9c48e33ab63a41391ac6c9f7fb6987`
- Baseline production `call_session.rs`: `125e1f846e7d562fce83c636e9d87b30e0d1518cdeca6dd894d0f7a26ede2d93`
- Baseline harness source snapshot: `bbb53dd6d28bf12d64e2613c8bd8808bf7f1dd66c845e07a19fee24bae99c56b`
- Private experiment driver: `130e8d58c0c4bc381271388dc2164e0f1fba6e8ba7e0f652d5499a86bc1ce767`
- Private combined replay JSONL: `dcf54cfe573b336d3dbd1cef44da708bba80bbbbae20de5cc27aae7ac1ab5ab6`

Hashes describe this lane's files; integration or line-ending changes can
change source hashes. No fixture, transcript, user path or runtime binary is
committed with this report.

## Checks and limits

The updated actual-source standalone Rust harness passed all **9 tests**:
7 existing segmentation/merge regressions and 2 additions for bounded,
matching latency timestamps and the first continuous-speech emission boundary.
The existing checks preserve short acknowledgements, silent/overlap-only
suppression, genuine repeated replies and UTF-8 bounds. The aggregate scorer
rechecked all 75 replay rows. Synthetic scheduler assertions exercise both a
replacement under overload and a non-overloaded schedule. `git diff --check`
passed. Full Cargo tests/release builds are delegated to the coordinator to
avoid parallel target use.

Ponytail self-review traced submission, bounded worker queue, generation
checks, result polling, diagnostics caller and Stop cleanup. No must-fix issue
was found within this small instrumentation change. Independent integration
review remains the coordinator's responsibility. The copied Graphify snapshot
did not match this checkout's source hashes, so it was used only for navigation
and the source/callers were traced directly.

No desktop, microphone, real call, playback, installation or new download was
used. These short public read-speech clips do not establish Italian Teams or
Discord accuracy, conversational turn-taking, memory consumption, true live
first-text latency, or the best possible model. The result is a defensible
baseline plus better diagnostics, not a claim that transcription is solved.
