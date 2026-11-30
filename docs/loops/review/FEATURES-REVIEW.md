# Independent feature review

Date: 2026-11-30. Reviewer: ASR lane, separate from feature author.

What this change does: adds explicit translation, retained-text recap, local
context import and text export to the native call panel. Finite text jobs use
the integrated subscription text worker and never start audio capture.

Reviewed feature commits `5a4e45c` and `d73429b`, corrections `3181952`,
`5878d46` and `4614fd7` (integrated at coordinator `7df6cbc`), and the
integrated coordinator callers in `assist.rs`, `call_ai.rs`, `assist_overlay.rs`
and `assist_layout.rs`. Read the connected submission, result, cleanup,
native-control and file paths using the project's Ponytail checklist. No
source or Git-index changes were made by this review.

## Resolved finding

1. **A recreated context box could silently omit manually entered context**
   (`src/assist_overlay.rs`, `apply_call`, revision-only context update;
   `src/assist.rs`, `start_call`, saved `call_context`).

   The user can type context, start a call, stop it, and later recreate the
   panel through a disable/re-enable or unavailable-monitor transition. Normal
   typed context is saved in `Assistant.call_context` while `context_revision`
   remains zero. A new window starts with an empty default `CallView` at
   revision zero. The revision-only condition does not restore the text to
   the native edit. The next explicit call/translation/summary reads the blank
   edit and omits the previously saved context.

   Smallest correction: refresh the native edit when the model context text
   changes as well as when its revision changes. Handle initial window state
   too. A model-text comparison preserves in-progress typing while the model
   value is unchanged and also handles an intermediate default view. Add a
   focused regression for nonempty model context at revision zero after
   recreation. Without this correction, subsequent AI requests can lose the
   user's context silently. This finding was sent to the coordinator before
   completing the review. Correction `5878d46` adds `!initialized` and covers
   direct recreation with a retained manager view. It does not cover panel
   disable/re-enable: disabling resets `OverlayManager.call_view` to default;
   re-enabling creates the window and first applies that default view, making
   it initialized. The later Assistant render has nonempty context at the same
   revision zero.

   **Resolved by `4614fd7`:** `context_needs_update` now also compares the
   previous and next model context text. In the exact disable/re-enable case,
   the initial empty/default view followed by nonempty retained text at
   revision zero returns true. Unchanged model snapshots return false, leaving
   newer native edits alone. The focused regression explicitly covers that
   two-stage initialization case, ordinary unchanged snapshots and imported
   revision changes. The integrated `apply_call` calls this helper before
   setting the edit and then stores the new view. Static re-review confirms
   that the original reachable failure is corrected. The final combined test
   gate is run by the coordinator, not this reviewer.

## Confirmed corrections and retained behavior

- `3181952` checks path components from the local root toward the leaf,
  rejecting a reparse parent before inspecting its child. The injected-probe
  regression asserts ordering and early rejection. This addresses the
  coordinator's original leaf-first finding.
- The same correction extracts `read_context(path)` used by the picker and
  actual local-temp fixture tests. Reads stop at 2049 bytes, enforce the
  2048-byte limit, UTF-8, permitted controls and extension, and reject missing
  files/directories. Leaf opening uses `FILE_FLAG_OPEN_REPARSE_POINT` and
  verifies the opened metadata before reading. Import has no automatic send.
- Export is explicit, bounded and selected by a native overwrite-confirming
  save dialog. Existing destination contents are not truncated until regular
  file/reparse checks on the opened handle have passed.
- All five new buttons now receive `BS_OWNERDRAW`, matching the existing call
  button renderer. Geometry assertions cover 300×480 DIP and DPI 96–192;
  source layout keeps text tools above Stop/export and consent in Controls.
- A finite job carries an epoch used as its submitted result sequence. Only
  one job is admitted. Stop increments the epoch and drops/stops the worker;
  close, settings, topology changes and new-call startup reach that cleanup.
  Results require matching epoch/sequence. The worker's locked Stop scrub
  prevents late result publication; no task action invokes audio confirmation.
- Recap uses only the complete retained buffer (maximum 16 KiB), with a
  retained-history label. Translation selects the last completed line and
  rejects an overlong line instead of silently truncating it. Original
  transcript and live suggestion remain separate from translation/recap.

No open concrete lifecycle, bounds, context-restoration or original-text
finding remains within the reviewed paths after `4614fd7`.

Not checked: no Cargo execution, API request, runtime, desktop, real audio,
rendered focus/readability or file dialog was exercised by this reviewer.
The coordinator reported 189 passing tests and a release build before the
latest corrections; those results are reported evidence, not reviewer-run
checks. Source path checks do not establish race-free filesystem ancestry
under concurrent directory replacement.

Native UI/runtime limits remain separate from the corrected context logic:
geometry assertions and source inspection do not prove rendered focus,
legibility, glass appearance, dialog behavior or actual audio transcription.
AI budget limits are also separate: bounded input/output and one finite job
do not establish a cumulative token/request allowance across live suggestions
and explicit translation/recap, nor availability within subscription quota.
No real service or quota behavior was tested by this review. Keep the release
classified as an experimental preview pending the coordinator's combined
checks and native UI verification.
