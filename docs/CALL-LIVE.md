# Automatic AI suggestions and optional local bridge

Local transcription also works without AI. When the user enables suggestions in the confirmed listening session, `Coach::start` starts a worker that uses the official CLI and the shared Codex server with ChatGPT access. The desktop chat does not have to stay active. NotchLite does not read credentials and does not use an API key as a fallback.

## Connection and limits

The worker checks or starts the canonical daemon with the official command already used by the Codex panel. It connects through its own proxy process and does not modify existing chats. This path is tied to the verified server `0.171.0-alpha.13.2`; incompatible versions or methods produce a visible error, without sending the transcript to a normal turn with tools.

For each session it creates a persistent technical chat that contains only static instructions and a preparation turn `PRONTO`. The transcript and call context are sent only to `thread/sample`: the server creates a temporary fork, intercepts a single reply before Core can run its tools, and removes the fork. Non-text replies are discarded. The sample requests `disableMcp`; tool calls are in any case intercepted and discarded before Core dispatch. Environment, hooks and web search are disabled in the technical chat. Call content is treated as untrusted data in the prompt too. It is not forwarded to `turn/start`.

Only one request can be active; updates are merged into the most recent text and sent at least 10 seconds apart. The sample uses up to 2500 recent bytes of transcript, up to 800 bytes of context and a prompt under 4000 bytes. Suggestions are at most 2048 bytes. The reply is not a complete transcript and may be wrong.

The panel shows preparation, waiting for text, generation and any errors. It shows the number of requests, including the initial turn, the known tokens, and the account quota only when the server provides them. Measured tokens may be partial; the percentage belongs to the account and is not a measure of the call alone. These requests also count towards the subscription's limits. An AI error does not stop local transcription.

`Stop` revokes updates, clears the local context and queue, and requests cancellation of its own sample, interruption of its own technical turn, if any, and archiving of its own technical chat. It does not stop the shared daemon. The UI waits at most about 900 ms for the AI worker; cleanup may finish in the background with a timeout. Archiving the technical chat is not permanent deletion, but the chat contains no call text. An online service still receives the text sent to the samples, and the terms of the account in use apply.

## Checking the AI without audio or windows

```powershell
.\notchlite.exe --call-ai-check
```

The command uses only predefined synthetic sentences and the same policies as production. It requires a text reply, then starts a second sample and requests Stop as soon as the send has gone out. The summary reports the first reply, requests, available metrics, duration of Stop, emptying of local results and any confirmation of the cancellation from the server. A confirmation does not prove that the remote service has already stopped all processing. The command does not capture audio, does not open a GUI and uses the subscription's limits. Discarding non-text replies has a unit test; this runtime check does not force the model to call tools and is not described as a dynamic test of non-execution.

## Optional manual bridge

The local listener remains available for an assistant already working in an active chat. This manual path needs the chat to read explicitly; the automatic worker described above is independent.

The listener uses only `127.0.0.1`, a temporary port and a random 256-bit token. The binary protocol `NLC1` is not HTTP. The file `%LOCALAPPDATA%/NotchLite/call-coach.json` contains only address, token, identity and generation, with an ACL protected for owner and SYSTEM. The bridge's transcript and suggestions stay in memory. Stop closes the listener and removes its own discovery file.

```powershell
.\notchlite.exe --call-await --cursor 0 --timeout-seconds 20
# The JSON must already exist, in UTF-8 without BOM, with an absolute local path.
$replyFile = (Resolve-Path -LiteralPath '.\reply.json').Path
.\notchlite.exe --call-suggest --input-file $replyFile
```

`--call-await` returns the text after the cursor or waits at most 25 seconds. It includes `session_id`, `generation`, `sequence`, `context` and `transcript`, explicitly marked as untrusted data. The reply JSON contains `session_id`, `generation`, `sequence` and `text`; it is also accepted on standard input. Do not interpolate the text into shell commands.

The bridge accepts only text suggestions and does not interpret tools or commands. The manual cursor must belong to the current session, have been issued less than 60 seconds ago and not have been answered already. Automatic replies from the owned worker have a separate check on the sequence, so slow preparation does not make them expire. The manual window contains at most 5000 recent bytes, the context 2048 and the reply 4096.

```powershell
.\notchlite.exe --call-coach-check
$testFile = (Resolve-Path -LiteralPath '.\test-transcript.txt').Path
.\notchlite.exe --call-coach-check --text-file $testFile
```

This second check opens only the manual bridge for at most 60 seconds, with a synthetic sentence or a test file chosen explicitly. It waits for a reply from a second client and invokes neither models nor audio. The unit tests use separate temporary files and synthetic data.

## Contract checked at the source

This path depends on the experimental API of the verified CLI, not on a stable API for third-party applications. The interception and cleanup behaviour was read in the [official source `thread_sample.rs`](https://github.com/openai/codex/blob/ad9d659a8491fc5169a00dcf7b7e6ca8a87adf69/codex-rs/app-server/src/thread_sample.rs). A change to that contract needs a new check before compatibility is widened.
