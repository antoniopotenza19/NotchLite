# Independent ASR review

What this change does: commit `aa32c237bc56d444dfcfc113b78a4c747ba0ca7e` retains the existing six-second transcription window after the shorter candidates increased word errors on the fixed replay set. It adds bounded submit-to-polled-result timing and pending-segment replacement counts to the call diagnostics.

Reviewer: a separate agent from the ASR implementation author. Scope: the commit, complete `src/call_session.rs`, its `src/assist.rs` callers, the connected queue/cancellation paths and tests in `src/call_stt.rs`, the replay report/scorer, and the existing private experiment driver, harness receipts and replay rows. Expected workload: one explicitly confirmed local call, one active transcription job and one latest pending job. Production files were not changed during this review.

## Result

No must-fix or should-fix issue was found in this scoped change. Looks good. Ship as an experimental preview, retaining the runtime limits below.

- `src/call_session.rs:16` keeps at most 32 timestamps. IDs are assigned monotonically by the session; the transcription worker processes jobs serially. Replaced/skipped IDs therefore cannot make a later valid result prune a still-active earlier job. A missing timestamp yields no invented duration. The replacement counter saturates.
- `src/call_session.rs:147` rejects a different capture generation before updating the tracker. `src/call_stt.rs:212` publishes under the same queue mutex used by Stop and rejects cancelled epochs. `src/call_session.rs:193` resets the new metadata after stopping the owned workers. `src/assist.rs:515` revokes capture and removes the session before retaining its final visible text.
- `src/call_session.rs:178` accurately labels the measure as the last submission-to-result time. It includes queueing, inference and polling; it excludes audio accumulation. Empty results can be timed, as documented. No inference, segmentation or merge behavior was changed by the instrumentation.
- The added tracker test covers pruning, replacement counting, a matching ID and an unknown ID. The first-emission test protects the six-second continuous-speech boundary. Existing connected tests cover silent/overlap-only suppression, short acknowledgements, repeated replies, bounded UTF-8 output, cancelled results and replacement of unread results. The private actual-source harness log records nine passing session tests; the reviewer did not rerun that executable.

## Evidence checked

The committed aggregate scorer was rerun against the existing private replay rows and fixture references, without reading or playing audio. It recomputed all word-edit/reference counts and reproduced the published profile/group aggregates: baseline 7/200 edits, followed by 12/200, 23/200, 23/200 and 13/200 for the four rejected candidates. The first-text medians and process totals also match the report.

A separate read-only consistency check confirmed 75 unique profile/clip pairs, the full expected 12 natural plus three degraded clips for every profile, and each stored first/last modeled completion time recalculated from segment emission times and measured subprocess durations. The published experiment-driver, combined-replay and baseline-harness-snapshot SHA-256 values match their existing private files. No transcript or fixture content was copied into this report.

The private driver uses the real segmentation/merge source with only the stated cap/pause substitutions, fixed decoding arguments and existing pinned assets. Its external capture/STT/AI harness interfaces panic if called. The replay scorer models one active plus one latest pending job; all recorded profiles had zero modeled pending replacements. Therefore serial first-text aggregation does not silently include jobs that the modeled queue would have discarded on this set.

The report explicitly identifies first text as a modeled quantity, excludes capture/rendering/AI delays, discloses sequential nonrandomized single-pass timing, and limits the result to the small fixed read-speech corpus. Retaining the baseline is supported for these comparisons; neither a best-model claim nor real Teams/Discord accuracy is established.

Verdict: Ship as an experimental preview.

Not checked: no Cargo/build, ASR runtime, live call, desktop, microphone, playback, RAM measurement or new benchmark execution was performed by this reviewer. The independent scorer checks existing text/timing evidence; it does not reproduce recognition or establish live latency. Full integrated checks remain the coordinator's responsibility.
