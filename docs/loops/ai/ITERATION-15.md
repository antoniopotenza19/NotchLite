# AI response loop — iteration 15

Scope: src/call_ai.rs, the Stop check in src/call_coach.rs, and the guarded text-sample sender in src/codex_bridge/transport.rs.

## Verified protocol budget

Independent review identified an error in the first implementation: widening the local wire allowance did not widen the pinned server's limit. The local upstream reference thread_sample.rs defines MAX_PROMPT_BYTES = 4000 and rejects a decoded prompt exceeding it. This correction enforces that limit in prompt construction and the dedicated sender. The unnecessary wire/buffer increase has been removed: every outbound RPC remains limited to 32768 encoded bytes and the tungstenite write-buffer ceiling is restored to 65536 bytes. Existing read limits, four-chunk proxy queue, authentication and socket restrictions remain unchanged.

All accepted context is preserved. start_task validates its raw limit of 2048 UTF-8 bytes and its actual JSON expansion before starting the CLI/bootstrap. It reserves space for the worst JSON expansion of a cleaned 512-byte intermediate. Ordinary 2048-byte context fits; heavily escaped context that cannot fit that reserve produces a clear synchronous error, without silently cutting content. A 4000-byte prompt can expand further on the outer wire; these are different limits.

## Reply scheduling

The first pending reply is eligible immediately after the verified static bootstrap. Quota polling no longer precedes that first sample. Later requests have a minimum start-to-start interval of two seconds for a likely question, four seconds otherwise. Classification changes priority only; ordinary statements still receive replies. One request runs at a time and only the latest pending transcript is retained.

The reply path accepts up to 8192 bytes, initially retains the latest 2500 bytes, then dynamically reduces that latest UTF-8 window until the full context, static instructions and JSON encoding fit 4000 bytes. Thus 2500 is a ceiling, not a promised effective window: a full context or many escaped characters leave less room. Context itself is never cut.

An already submitted sequence cannot be replayed. A useful completed response may appear while newer speech is pending, preventing continuous-input starvation; older results cannot replace newer ones. Recognized rate-limit errors allow two retries after five and fifteen seconds, unaffected by fresh transcript chunks. Stop clears pending input/context/suggestions, wakes waits and guards late publication. Only owned cancellation acknowledgement may update after Stop.

## Explicit text tasks

Trusted UI selects TextTask::{Reply, TranslateItalian, TranslateEnglish, Summarize}. Worker::start_task(generation, context, task) preserves the submit, snapshot and stop interface; start remains Reply. Each finite worker accepts one submission. Translation accepts at most 2500 bytes and summary at most 16384 bytes. Oversized input is rejected, with no silent source truncation.

Translations partition all accepted input into UTF-8 chunks sized against the exact JSON prompt/context budget. A whitespace boundary is preferred when available near the cut. Each request contains full context. Complete translated pieces are joined in order; a piece or combined translation exceeding 4096 bytes produces an error instead of publishing partial text.

A summary fitting one prompt uses one request. Longer input is entirely partitioned into map requests without context. Each map returns concise notes of at most 512 bytes. Budgeted reduction requests combine those notes when necessary; the final synthesis includes the full accepted context. Intermediate text exceeding 512 bytes causes a clear error, with no truncation. Reduction has at most eight rounds. Output is published only after the entire finite task succeeds; final plaintext is limited to 4096 bytes. Invalid/empty/nontext output fails explicitly.

Finite work is bounded by 64 sample attempts, including rate-limit retries, and an 85-second global deadline starting at Worker creation. Every non-cleanup RPC uses the smaller of its normal timeout and remaining global time; bootstrap waiting, chunk boundaries and retry waits also check Stop/deadline. Cleanup remains separately bounded. This leaves margin before the feature UI's 90-second timeout. The static bootstrap turn is additional to the sample-attempt bound. Progress identifies map, reduction, final synthesis or translation part counts; it does not claim to be live transcription. A large input or slow provider can legitimately fail the deadline without publishing a partial answer.

The official shared server, pinned version 0.171.0-alpha.13.2, ChatGPT account requirement and OpenAI provider without fallback remain unchanged. A persistent seed contains only static task instructions and a static technical turn. All source text, imported context, map notes and reductions remain untrusted data in intercepted text-only samples. No tools, hooks, apps or approvals are executed from transcript content. The returned model is reported as observed.

## Headless diagnostics and checks

--call-ai-check keeps the existing synthetic reply/cancellation flow. --call-text-check summary|italian|english uses the exact finite Worker contract with fixed synthetic text/context only; it accepts no file or transcript argument. The summary fixture is now longer than 4000 bytes to exercise map/final handling. Invalid arguments fail before GUI startup. The diagnostic waits at most 110 seconds, while its finite Worker has the stricter 85-second limit, then reports actual model, phase times, result/error, Stop duration and logical state scrubbing. It identifies syntheticInput=true, audioCaptured=false, guiOpened=false and omits account quota/credentials.

Deterministic checks cover exact 4000-byte boundaries, UTF-8/JSON escaping, full translation/summary input coverage, full normal 2048-byte context, synchronous rejection of heavily escaped context, reduction convergence under worst cleaned intermediate escaping, intermediate/output overflow, finite attempt/deadline/duplicate-input bounds and Stop before a quota retry. Existing tests cover scheduling, bursts, stale publication, quota backoff and late results. Transport checks cover decoded prompt limits, oversized UTF-8 prompts, exact safe schema and one retained escaped frame on WouldBlock.

This worker ran git diff --check; updated Rust tests and service diagnostics are delegated to the coordinator. No desktop, audio, microphone, API request, runtime/model installation or new dependency was used by this worker. The source-level cadence is a policy, not measured model latency. Bootstrap and server generation remain on the critical path; diagnostic preparation/sample/first-suggestion timings distinguish them. Real Teams/Discord accuracy, Windows/DPI behavior, RAM and live call latency remain unmeasured here.
