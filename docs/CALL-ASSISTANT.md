# Call assistant — preview 0.1.10

Turn on **Settings > Call assistant**. The panel at the top right of the second monitor offers **Trascrivi** (Transcribe), **Trascrivi + AI** (Transcribe + AI), **Ignora** (Ignore) and **Stop**. Detecting a possible call does not start listening.

**Trascrivi** captures the audio played by the selected app and transcribes it locally with Whisper. **Trascrivi + AI** adds a text bridge to the shared local Codex server, which generates automatic suggestions using the ChatGPT access of the official CLI. The simple mode does not create that link and does not need a Codex server.

## Use

1. Prepare the local engine with `tools/Setup-CallTranscription.ps1`.
2. When a possible call is reported, check the selected app. If detection misses it, you can manually choose an app with audio output. The goal field is optional and serves the AI mode.
3. Press **Trascrivi** or **Trascrivi + AI**. The red indicator stays visible while starting, listening and stopping; Stop is always available.
4. Text appears sentence by sentence, after a pause or a segment of about six seconds. Recognition can make mistakes.
5. **Stop** ends the audio and leaves the text readable. **Close** closes the panel and stops listening. A new session needs confirmation.

**Settings > Notch monitor** moves the main notch between screens. **Assistant monitor** separately chooses the secondary monitor for the panels. When they share a screen, the call panel leaves the open notch's strip free. A title, larger fonts and the labels **Trascrizione** (Transcription) and **Suggerimento AI** (AI suggestion) separate the two areas; the text follows new sentences only if you have not scrolled up by hand. [Monitors and limits](MONITORS.md).

The local runtime is already prepared on the development PC. Another PC needs the optional setup. Enabling the page does not confirm listening.

## AI chat

In AI mode the panel shows preparation, waiting for text, generation and any errors. Suggestions do not need this desktop chat to keep working. They use text requests on the shared local Codex server and count towards the subscription's limits; the available counters are shown in the status. A compatible official server must already be running: [preparation](CODEX-SHARED-SERVER.md), [protocol and limits](CALL-LIVE.md).

Audio stays in the local engine. The recent transcript and the goal are sent to the AI service only after **Trascrivi + AI**. The link uses `thread/sample`, with temporary samples and no tool execution from the call's text. The server's persistent seed contains only a static message. It does not copy credentials, does not add text to chats already open and does not use an API key with separate billing. Stop also revokes the AI requests. The manual bridge for an active agent remains a separate function, documented in CALL-LIVE.md.

Chats already open in the server embedded in Codex Desktop remain separate from the shared-server dashboard described in CODEX-DASHBOARD.md. The call bridge is a separate text integration.

## Scope and detection

Capture uses the Windows process-loopback API for the chosen process and its children. It requires build 20348 or later; the development PC meets this requirement. It does not use the microphone and does not fall back to the audio of the whole system. A browser may include other tabs or sounds: isolating one person is not guaranteed.

The WASAPI catalogue correlates active render sessions and communications/ducking notifications by session identity. Music alone does not prove a call. Some apps manage their own mixer and do not generate the expected notifications, which is why manual selection exists. End and start notifications very close together on the same session may also fail to produce a new suggestion: detection is heuristic.

PID, creation time and session must match. Loss of the session, PID reuse, audio errors, monitor or DPI changes and a full queue stop the capture. No source change or restart is automatic.

## Resources and stopping

The MTA worker owns and releases the WASAPI interfaces. Late callbacks and owned parameters remain valid; pending activations are limited to two. The queue holds at most 32 PCM blocks of 100 ms, mono 16 kHz.

The controller forms bounded segments with a short overlap at forced cuts and also keeps short replies. It deduplicates only consecutive segments that actually overlap. STT queues and results are bounded; any replacements are reported in the panel.

Stop first revokes audio and generations, then cleans up IPC and the transcriber. Late results are not forwarded. A fatal STT error stops listening. Recent text stays in the panel's memory. Whisper uses temporary WAV and text files with an owner/SYSTEM ACL, normally deleted at the end or on Stop; a crash may leave residue. See [CALL-TRANSCRIPTION.md](CALL-TRANSCRIPTION.md) for the model, licenses and measurements of Whisper alone. The GUI's RAM during a real call has not been measured.

## Checks

Layout and segmentation tests are separate from tests on audio files and from the AI server diagnostics. Details of the current build are in the [iteration record](review/iteration-14/VALIDATION.json). The Italian comparison now also uses public FLEURS speech and real Rust segmentation; it does not certify accuracy on your Discord call. Testing does not require a microphone or a recording of your call.

0.1.12 shows the session's Whisper profile and, in AI mode, the model actually returned by the Codex server. In the last test it was `gpt-6.2-sol`, effort `low`; the model follows the server's configuration and is not fixed in the notch's code. Only the transcriber stays local; **Trascrivi + AI** sends text to the service with the ChatGPT access already provided for. The optional setup allows Turbo Vulkan or Small CPU: see [local engine and measurements](CALL-TRANSCRIPTION.md). Stop and a new confirmation are needed after a profile change; the setup does not start listening.

Sources: [Microsoft process loopback](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/), [ducking](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessionmanager2-registerducknotification), [session identity](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiovolumeducknotification-onvolumeducknotification), [whisper.cpp](https://github.com/ggml-org/whisper.cpp).

In 0.1.13 the panel starts in Lettura (Reading). Controlli (Controls) contains source, context, profile and audio/ASR counters. A confirmed capture goes back to reading; Stop stays visible. Notices distinguish no packets, silence, input below threshold and engine processing. Monitor start errors are visible even with the dashboard off. [Teams and diagnostics](TEAMS-DIAGNOSTICS.md). The problem in the reported call has not been reproduced.
