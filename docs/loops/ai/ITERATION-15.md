# AI response loop — iteration 15

Scope: `src/call_ai.rs`, the Stop check in `src/call_coach.rs`, and the dedicated bounded text-sample sender in `src/codex_bridge/transport.rs`.

## Behavior

- The first pending transcript is eligible immediately after the verified static bootstrap. Account quota polling no longer precedes that first sample.
- Later reply requests use a minimum start-to-start interval of two seconds for a likely question, four seconds otherwise. Classification only changes scheduling priority; ordinary statements are still processed. One request runs at a time and only the newest pending input is retained.
- Sequence numbers already taken into an in-flight request cannot be queued again. A completed response can still appear while a newer transcript is pending, avoiding starvation during continuous speech. An older sequence cannot replace a newer displayed response.
- Recognized rate-limit errors allow two retries, after five and fifteen seconds. New transcript input cannot bypass that backoff. Exhaustion produces a clear error; other service/protocol failures do not trigger speculative retries.
- Stop clears pending input, context and suggestion, wakes the scheduler and prevents late result/error publication. Only the owned cancellation acknowledgement may subsequently change.

## Explicit text tasks

`TextTask::{Reply, TranslateItalian, TranslateEnglish, Summarize}` is selected by trusted UI code. `Worker::start_task(generation, context, task)` shares the existing `submit`, `snapshot` and `stop` interface. `Worker::start` remains the reply path.

Context is at most 2048 UTF-8 bytes and is fully included. Translation input is at most 2500 bytes; summary input at most 16384 bytes. Oversized explicit input is rejected rather than silently truncated. The existing reply path accepts up to 8192 bytes and retains its latest 2500 bytes. Accepted task data remains JSON-encoded untrusted text. Returned plaintext is limited to 4096 bytes. An empty/nontext finite-task response produces an error rather than leaving the UI waiting indefinitely.

The transport keeps ordinary/dashboard outbound requests at 32768 encoded bytes. A dedicated sender permits at most 131072 encoded bytes only for an exact `thread/sample` envelope: bounded string IDs, a text prompt, `disableMcp=true`, `interruptOnCancel=true`, `effort=low`, and no extra fields. This accommodates the worst double-escaped accepted transcript/context. Its prompt bound is 114688 bytes; the finite tungstenite write-buffer ceiling is 262144 bytes including framing/queued output. The existing four-chunk proxy queue, read limits, local socket, authentication and write deadlines remain unchanged. This is a capacity ceiling, not a measured RAM value.

The provider and protocol boundaries remain: official shared Codex server, verified version `0.171.0-alpha.13.2`, ChatGPT account only, OpenAI provider without fallback, static seed/technical bootstrap only, text-only intercepted samples, no tools, hooks, apps or approvals executed from transcript content. The actual returned model remains exposed without inventing a model name.

## Verification and limits

New deterministic tests cover first-input scheduling, question/statement intervals, continuous-input coalescing, stale sequences, bounded quota retries, late post-Stop publication, exact context/input preservation, JSON expansion and finite-task nontext errors. Transport checks cover worst escaped 16KiB plus 2KiB, wrong methods/extra tools/oversized payloads, and a single retained large WebSocket frame on WouldBlock. They use synthetic strings, an in-memory stream and a pure duration clock; no call audio is involved.

Build/test execution is coordinated in the integration worktree. At this source handoff, these tests have been authored but not run locally. `git diff --check` passed. No desktop, microphone, call, account request, runtime installation or new dependency was used by this worker.

The previous ten-second cadence and possible initial five-second quota lookup were code-path bounds, not a measured latency distribution. The replacement cadence is also a scheduler policy, not a promise that model generation finishes in two seconds. Static bootstrap and server generation remain on the critical path. The synthetic `--call-ai-check` now reports preparation, sample round trip and first-suggestion milliseconds separately so integration evidence can distinguish them. RAM, real call latency and Teams/Discord behavior remain unmeasured here.

## Finite-task headless diagnostic

`--call-text-check summary`, `--call-text-check italian` and `--call-text-check english` each exercise the exact public `Worker::start_task` / `submit(1, fixed_text)` / `snapshot` / `stop` contract used by the feature UI. Each selects a fixed short synthetic phrase and fixed synthetic context compiled into the program; no transcript, file path or additional input argument is accepted. Invalid task names, missing/extra arguments, combined diagnostic switches and equals-style variants fail before GUI startup. The existing `--call-ai-check` flow remains unchanged.

The check waits for a text result, an error, or a 110-second deadline, then stops the worker. Its JSON includes the task, actual returned model if known, response/error, preparation and sample round-trip time, first-suggestion time, Stop duration and logical result/pending/context scrubbing. `syntheticInput=true`, `audioCaptured=false` and `guiOpened=false` identify the scenario. Errors print the available structured evidence and return a failing result; constructor failure has no worker to stop. The check omits account quota and credentials. It still uses the same pinned protocol, subscription/provider gate, static seed and intercepted text-only sample path, without adding a provider, model or tool.

Argument parsing has a deterministic test, including rejection of file-shaped input. The implementation worker did not execute the diagnostic or run Cargo; the coordinator owns integrated build and any authorized finite-task service check. A successful synthetic service result does not establish UI/DPI behavior, long-call accuracy or real call latency.
