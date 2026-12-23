# AI answers on command — preview 0.1.18

Local transcription also works without AI. The current flow is **Transcribe + AI**, then **Answer** or **Ctrl+Caps Lock** when you want the question processed. The first choice confirms capture and grants the AI permission; it does not start the Coach, an AI worker, a server or any sending of the transcript. The desktop chat does not have to stay actively running. NotchLite does not read credentials and does not use an API key as a fallback.

## The question boundary and continuous listening

The command collects the samples already delivered to `AudioMonitor` and seals the current portion. It is a boundary of the controller, not a measure of the exact hardware instant of the press. The final segment is closed and the controller waits for all ASR results up to that boundary before creating the AI job. It does not send only the text that had already appeared on screen.

During this wait and the generation, capture and transcription continue: new sentences stay for the next send. Only one question can be waiting or in progress; double clicks and repeated keys do not create other requests. After an error, **Answer** explicitly retries the same sealed question, with context and language fixed at that boundary. No new attempt starts merely because text arrives.

The answer requires two sections: **Domanda riletta:** and **Risposta suggerita:** in Italian; in EN they are **Question reviewed:** and **Suggested answer:**. The review must preserve negations, numbers, identifiers and uncertainties, correcting only evident ASR errors. The original stays in the transcript. An ambiguous question can produce a request for clarification; the AI review can still be wrong.

The shortcut is registered with a visible panel and a confirmed **Transcribe + AI** session; it does not move the focus. During a job it stays reserved but does not send duplicates. If registration fails, a notice points to the **Answer** button, which remains available. Hiding or minimising the panel, Stop or closing it withdraws the shortcut. Monitor/DPI or settings changes stop the work and need a new confirmation.

The audio path respects the confirmed source: process and children, or **Audio output · device name**. The output mode, explicitly requested by the user on 1 December 2026, captures the mix of all apps played on that device. The microphone stays excluded. It is not an automatic fallback from a per-app source: it needs a choice and a new consent. Notifications, other tabs, your own audio played back or a remote echo can appear; speakers are not separated. The output is tied to the exact ID, does not follow another default and stops if it is removed or invalidated. NotchLite does not change Windows' audio routing or settings. [Use and source](CALL-ASSISTANT.md), [C++ call in English](CPP-CALL.md).

## Connection and limits

Only after the command, once the ASR barrier is complete, does the AI job check or start the canonical daemon through the official manager already used by the dashboard. The daemon may already be running for other clients; the call path does not start it on confirmation alone. It uses its own proxy and does not modify existing chats. Provider and protocol stay unchanged: the verified server is `0.171.0-alpha.13.2`; incompatible versions/methods produce a visible error. The actual model follows the server's configuration and is shown when returned: the audio source choice in 0.1.18 does not change the model.

Each job creates a persistent technical chat with static instructions only and a `PRONTO` preparation turn. Question and context are sent to `thread/sample`: a temporary fork intercepts an answer before tools are executed and is removed. Non-text answers are discarded; `disableMcp`, disabled environment, hooks and web search remain part of the policy. Call data are not forwarded to `turn/start`.

The question buffer holds at most **16 KiB UTF-8 or 256 ASR units**. If it exceeds the limit, no incomplete question is sent: press **Stop** and confirm a new session. The visible text is a recent window, not the whole recording. The wait for ASR completion expires after **45 seconds**; the finite AI job has a limit of **85 seconds**, including preparation. These are not guaranteed response times and no answer within two seconds is promised.

The accepted context stays limited to 2048 bytes. Each prompt respects 4000 UTF-8 bytes after JSON encoding and instructions; a context that expands too much is rejected before the start. A long question is split into notes and reduced before the final review, within the job's limits; it can consume several requests. Answers have at most 4096 bytes. The current path does not use the old automatic window of the last 2500 bytes as the whole question.

Controls shows preparation, returned model, requests (including the initial turn), known tokens and quota when available. Tokens can be partial and the percentage concerns the account; it is not a measure exclusive to the call. Requests consume the subscription's limits. Audio stays local; the online service receives the text sent to the samples under the account's terms.

**Stop** cancels capture, sealed portion, new queue and AI job, leaving the text already visible. Late results are not published. The worker requests cancellation of its own sample, interruption of any technical turn and archiving of its own chat; it does not stop the shared daemon. The UI waits at most about 900 ms for the AI worker; remote cleanup can continue with a timeout. A confirmation from the server does not prove that all processing stopped immediately, and archiving is not permanent deletion.

Build status and current checks: [output19/STATUS.md](loops/output19/STATUS.md). The manual send flow and the C++ replay of 0.1.16 remain in the [historical record](loops/manual17/STATUS.md). Earlier records remain historical. Synthetic tests and replays do not prove accuracy, latency or the panel's rendering during a real Teams/Discord call. In the real 12-second check on the output chosen by the user, the coordinator observed PCM with signal and completion without errors; the samples were discarded, without opening microphone, ASR, AI or GUI. It is a check of the audio path, not of the AI answer, of headphones or of a Teams call. [Level report](loops/output19/OUTPUT-LEVEL.json).

## Legacy diagnostics: continuous worker and IPC fixture

The following commands are kept to verify the historical components. The current `CallSession` **starts neither `Coach::start` nor the manual IPC listener**: `--call-await` and `--call-suggest` do not read or update the production session of 0.1.18. Do not use them to connect a desktop chat to the current call.

```powershell
.\notchlite.exe --call-ai-check
.\notchlite.exe --call-cpp-check
```

`--call-ai-check` uses fixed synthetic sentences and the old worker: it asks for an answer, then for a second sample to be cancelled after sending. It reports the answer, the available metrics and the duration of Stop. `--call-cpp-check` sends three synthetic C++ questions through the continuous English path. Both use the configured service and consume quota; they do not capture audio or open a GUI. They do not exercise the whole current flow key → ASR barrier → review and do not certify C++ correctness or that no tool is dynamically executed. The worker's historical cadence (2/4 seconds) is neither a promised latency nor a scheduler active in the current call.

The IPC fixture uses `127.0.0.1`, a temporary port and a random 256-bit token. The binary protocol `NLC1` is not HTTP. `%LOCALAPPDATA%/NotchLite/call-coach.json` contains address, token, identity and generation with owner/SYSTEM ACLs. Text and suggestions stay in memory; closing the fixture removes its own file.

For a deliberate trial of the fixture, a first client can start:

```powershell
.\notchlite.exe --call-coach-check
# Variant: absolute local path of a test TXT already prepared.
$testFile = (Resolve-Path -LiteralPath '.\test-transcript.txt').Path
.\notchlite.exe --call-coach-check --text-file $testFile
```

They are alternatives: the fixture stays open for up to 60 seconds with a synthetic sentence or the chosen file; it invokes neither models nor audio. A second diagnostic client can use:

```powershell
.\notchlite.exe --call-await --cursor 0 --timeout-seconds 20
# JSON already prepared in UTF-8 without BOM, with an absolute local path.
$replyFile = (Resolve-Path -LiteralPath '.\reply.json').Path
.\notchlite.exe --call-suggest --input-file $replyFile
```

`--call-await` waits at most 25 seconds and returns `session_id`, `generation`, `sequence`, `context` and `transcript` marked as untrusted. The reply contains `session_id`, `generation`, `sequence` and `text`, also through standard input. Do not interpolate text into a shell. The cursor must belong to the current fixture, be less than 60 seconds old and not have been answered already. The manual window is 5000 bytes, the context 2048 and the reply 4096. These IPC limits are distinct from the production question buffer.

## Contract verified at the source

The path depends on the experimental API of the verified CLI, not on a stable API for third-party applications. The interception and cleanup behaviour was read in the [official source `thread_sample.rs`](https://github.com/openai/codex/blob/ad9d659a8491fc5169a00dcf7b7e6ca8a87adf69/codex-rs/app-server/src/thread_sample.rs). A change of the contract needs a new check before widening compatibility.
