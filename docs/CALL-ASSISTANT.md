# Call assistant — preview 0.1.24

**Current view, 0.1.24:** the approved 560×360 graphite shape, with only Answer and Stop in the reading view and Controls in the header. Summary, export and translations are no longer exposed. To use Answer, start **Transcribe + AI**, choosing the Auto language for the IT/EN trial; no request is sent automatically. [Use and current checks](loops/capsule23/STATUS.md). Descriptions of the old tools in the historical sections stay as an archive.

Turn on **Settings > Call assistant**. The panel starts at the top right of the second monitor and offers **Transcribe**, **Transcribe + AI**, **Ignore** and **Stop**. Detecting a possible call does not start listening.

**Transcribe** captures the confirmed source, a process or an audio output, and transcribes it locally with Whisper. **Transcribe + AI** grants permission to send a question when you press **Answer** or **Ctrl+Caps Lock**. Confirming alone does not start the Coach, an AI worker, a server or any request: the text keeps accumulating locally. The simple mode does not use the Codex server.

## Use

1. Prepare the local engine with `tools/Setup-CallTranscription.ps1`.
2. Open **Controls** and check the source. You can open Call assistant by hand and choose **Audio output · device name**, even without a detected call or an active Teams session. The per-app entries remain available. The goal field is optional and is used by the AI mode.
3. Choose the language of the new session: **EN · English** for a call in English, **IT · Italiano**, **Auto** or **Profile**. Then press **Transcribe** or **Transcribe + AI**. The red indicator stays visible while starting, listening and stopping; Stop remains available.
4. Text appears in successive sentences, after a pause or a segment of about six seconds. Recognition can make mistakes. In AI mode, let the question finish and press **Answer** or **Ctrl+Caps Lock**.
5. The command collects the samples already delivered to `AudioMonitor` and seals the current portion; it does not measure the exact hardware instant of the key. Before sending to the AI it waits for all ASR results up to that boundary, including the final tail of the question.
6. The panel shows **Question reviewed:** and **Suggested answer:** (for an Italian session the AI writes **Domanda riletta:** and **Risposta suggerita:**). The original ASR text stays separate. The review cautiously corrects only evident errors and may ask for a clarification; it does not make a doubtful transcript certain.
7. Transcription continues for the next question even while the AI is generating. A second send during the work is ignored. After an error, **Answer** explicitly retries the same sealed question without adding the new sentences to it; no new attempt starts automatically.
8. **Stop** ends capture and AI requests, keeping the text already visible. **Close** closes the panel and stops the work. A new session needs confirmation.

The shortcut is available only with a confirmed **Transcribe + AI** session and a visible panel, even without bringing it to the foreground. During the work it stays reserved but does not send duplicates. If Windows cannot register it because it is taken, a notice appears and **Answer** remains usable. Hiding or minimising the panel, or Stop, withdraws the shortcut; a real change of the screen configuration or of the settings needs a new confirmation. Dragging by hand between monitors keeps the work.

**Settings > Notch monitor** moves the main notch between screens. **Assistant monitor** separately chooses the secondary monitor for the panels. When they share a screen, the call panel leaves the open notch's strip free. The title, larger fonts and the labels **Transcript** and **AI answer** separate the two areas; the text follows new sentences only if you have not scrolled up by hand. [Monitors and limits](MONITORS.md).

On the development PC the local runtime is already prepared. Another PC needs the optional setup. Enabling the page does not confirm listening.

## Graphite panel and free position

The DWM frame recalls a light glass in Graphite, with an opaque body and reading areas. **Segoe UI Variable Text** aligns the panel with the notch: body 16, controls 14, title 15 and labels 12 DIP. The system may substitute the font if it is not available. Transparency, high contrast and energy saver keep an opaque fallback; there are no new timers and no fonts to download. [Style and limits](APPEARANCE.md).

Drag the **Call assistant** title to move the box, also between the primary and secondary monitor, below the notch. Transcription and AI continue during the gesture. The panel stays entirely within the available space and remembers its relative position in DIP and its monitor, without reloading the settings or writing at every movement. The size stays in the separate file `call-panel-size.json`; the position uses `call-panel-position.json`.

A **double-click on the title** restores the automatic position at the top right. If the panels do not fit, the manual position is kept and a notice is shown. Resizing from the edges, already available, and the Enlarge/Compact buttons stay active. In manual mode you can place the box over the dashboard; text updates do not anchor it again. **Not saved** on the button lets you retry saving the layout. The double-click restores the secondary chosen in Assistant monitor. Changing the setting or disconnecting a screen keeps the normal new confirmation.

The box remains a separate `WS_EX_TOOLWINDOW` window, with the request for exclusion from captures applied before it is shown. Moving it keeps the HWND and the request. To share a single window keep **Exclude from capture** on and check the preview in the client you use: the Windows protection does not guarantee every capture path. [Sharing and limits](SCREEN-PRIVACY.md).

## AI chat

Only after **Answer**, once the sealed portion has been transcribed, does a finite AI job start on the shared local Codex server. It does not require this desktop chat to keep working. Preparation, generation and errors are visible; the actual model and the available counters appear in Controls. It needs a compatible official server: [preparation](CODEX-SHARED-SERVER.md), [protocol and limits](CALL-LIVE.md).

Audio stays in the local engine; the transcribed question and the accepted context are sent to the AI service only on command. The link keeps `thread/sample`, temporary samples and no tool execution from the call's text. The persistent seed contains only static instructions. It does not copy credentials, does not add text to chats already open and does not use an API key with separate billing. Requests consume the subscription's limits; partial tokens and the account's quota are not costs exclusive to the call. An AI error lets transcription continue. Stop revokes both activities.

The old continuous Coach and the manual IPC listener are not started by the current `CallSession`. The commands kept in CALL-LIVE.md serve legacy diagnostics, not to connect this chat to the current panel. Chats already open in the server embedded in Codex Desktop remain distinct from the dashboard on a shared server described in CODEX-DASHBOARD.md. The call bridge is a separate text integration.

## Scope and detection

The source menu distinguishes two scopes, both with explicit confirmation:

| Choice | Captured audio |
| --- | --- |
| Exact process or Teams · whole app | Audio of the indicated process and its verified children; needs an active render session |
| Audio output · device name | Mix of all apps played on that headset, speaker or other Windows output; does not need Teams to be active |

The microphone stays excluded. The modes do not separate speakers: content from other tabs, notifications, your own audio played back or a remote echo can enter their respective scope. For the output this explicitly includes all apps on the device, as the user requested on 1 December 2026. That choice is not a fallback: a silent per-app source is not automatically converted into output capture.

For headphones open **Call assistant → Controls**, press Stop if needed, choose the correct **Audio output** entry and confirm **Transcribe**. The **default/communications** markers describe the Windows roles; they do not impose a choice. NotchLite does not redirect Teams or other apps and does not change the default devices. If the call app uses another output, that call's sound does not appear in the chosen source.

Consent stays tied to the exact ID of the output. The name, or a change of default, does not make it follow a different device. Removal, invalidation or an error stop listening; to restart, confirm an available source again. Stop also requires a new consent. Outputs are offered as manual choices and their presence causes neither a call notice nor automatic listening.

Process loopback needs Windows build 20348 or later; event-driven output loopback needs build 15063 or later. Both modes use the transcriber's limited PCM path. [Procedure and diagnostics without a GUI](TEAMS-DIAGNOSTICS.md).

The WASAPI catalogue correlates active render sessions and communications/ducking notifications by session identity. Music alone does not prove a call. Some apps manage their own mixer and do not generate the expected notifications; manual selection is available for this reason. End and start notifications very close together on the same session may also fail to produce a new suggestion: detection is heuristic.

For per-process sources, PID, creation time and session must match. For the output, the same active render device must remain available. Losing the source, an audio error, a monitor/DPI change or a full queue stop capture. No source change or restart is automatic.

## Teams source and audio diagnosis

The initial proposal remains the exact process of the audio session. If you hear the voice but the panel reports silence, press **Stop**, then explicitly choose **Microsoft Teams · whole app**, when available, and confirm **Transcribe** first. Check that text arrives before confirming **Transcribe + AI**, after another Stop. The variant starts from a verified Teams ancestor and includes its children; it also includes other content played by those processes. It captures neither the microphone nor all Windows audio, and it does not separate speakers.

The variant requires a limited Teams/WebView2 chain, consistent creation times and the same full executable path among the Teams ancestors. The handles of the verified processes stay open to check that they are alive. The option is missing if no distinct Teams ancestor is verified; it does not switch automatically to another process. Two exact entries with the same PID filter the same process and its children, even when they rest on different native sessions: switching only between those entries does not change the scope.

**Controls** shows the source meter maximum and the PCM maximum since consent, on a 0–32768 scale, packets, samples and how many packets Windows reported as silent. The meter is read every two seconds: it can miss a short voice, does not distinguish voice from noise and does not demonstrate the transcriber's accuracy. Meter and PCM are not a calibrated comparative measure, also because of possible differences in volume and reading instants. After Stop the numeric diagnosis stays in memory until the next consent; it is not a recording of the audio. [Teams procedure](TEAMS-DIAGNOSTICS.md).

## Resources and stopping

The MTA worker owns and releases the WASAPI interfaces. Late callbacks and owned parameters stay valid; pending asynchronous process loopback activations are limited to two. The output client is opened only after its identity is confirmed. The queue holds at most 32 PCM blocks of 100 ms, mono 16 kHz.

The controller forms limited segments with a short overlap at forced cuts and also keeps short replies. It deduplicates only consecutive segments that actually overlap. STT queues and results are limited; a full queue stops the session without silently replacing segments.

Stop first revokes audio and generations, then clears queues and transcriber. Late results are not forwarded. A fatal STT error stops listening. The buffer of the question not yet sent holds at most 16 KiB UTF-8 or 256 ASR units. If it exceeds the limit, transcription can continue but the incomplete question is not sent: press Stop and confirm a new session. The recent text view, also limited, is not a complete archive of the call.

The ASR wait for the sealed portion has a 45-second limit; on timeout you can explicitly retry the same question. The finite AI job has an 85-second limit, including preparation; long questions may need several text samples. These are operating limits, not a promise of a fast reply or one within two seconds.

Recent text stays in the panel's memory. Whisper uses temporary WAV/text files with owner/SYSTEM ACLs, normally deleted at the end or on Stop; a crash can leave residues. See [CALL-TRANSCRIPTION.md](CALL-TRANSCRIPTION.md) for the model, licences and measurements of Whisper alone. The GUI's RAM during a real call has not been measured.

## Checks

0.1.21 has **246 local tests and a release build passed** on frozen sources. Fingerprints and limits are in the [polish22 record](loops/polish22/STATUS.md). The historical GDI check of 0.1.20 on an in-memory DC confirms the requested family without creating windows; it does not prove visual rendering. Desktop, real dragging, native DPI, notch timings, hotkey, sharing and RAM of the new UI are still to be tested. The audio output measurement below remains historical, from 0.1.18.

Layout and segmentation tests are separate from tests on audio files and from real capture. Status, build and actual measurements of preview **0.1.18** are in [output19/STATUS.md](loops/output19/STATUS.md). The coordinator reported 226 local tests and a GNU build on still sources, plus the reading of seven outputs and one native session without capture.

After the user's explicit choice, the coordinator also ran the real 12-second check on the selected output: completed without errors, listening observed, 1198 packets and 191649 samples, PCM peak 3977/32768 and zero packets reported as silent by Windows. The samples were discarded without saving them; microphone, ASR, AI and GUI were not started. This verifies that PCM arrives from the chosen device, not a headset, a Teams call or the accuracy of the text. [Sanitised counters](loops/output19/OUTPUT-LEVEL.json).

The [0.1.17 record](loops/teams18/STATUS.md), with 220 local tests and a GNU build on still sources, concerns the per-process Teams variant and a metadata-only check after the call had ended. It does not test this new output capture. The 0.1.16 record remains in [manual17/STATUS.md](loops/manual17/STATUS.md). The earlier [0.1.14 record](review/iteration-14/VALIDATION.json) remains historical. The Italian comparison now also uses public FLEURS speech and real Rust segmentation; it does not certify the accuracy of your Discord call. The 0.1.16 replay uses two synthetic English WAVs through session, STT and finite AI job: the first request concerns unique/shared_ptr, the second move semantics; the original text keeps both. The observed model is `gpt-6.1-sol`. The durations of about 8.5 and 8.6 seconds measure worker start → result and Stop, excluding the preceding ASR; they are not complete call latencies. [Replay evidence](loops/manual17/REPLAY.json), [validation](loops/manual17/VALIDATION.json). No test of the OS key, real capture, GUI or RAM during the call is implied.

The synthetic test does not need a microphone or a recording of your call.

0.1.12 shows the session's Whisper profile and, in AI mode, the model actually returned by the Codex server. In the historical 0.1.16 replay it was `gpt-6.1-sol`; the model follows the server's configuration and is not fixed in the notch's code. The transcriber alone stays local; **Answer**, after the **Transcribe + AI** consent, sends text to the service with the ChatGPT access already in place. The optional setup allows Turbo Vulkan or Small CPU: see [local engine and measurements](CALL-TRANSCRIPTION.md). Stop and a new confirmation are needed after a profile change; the setup does not start listening.

Sources: [Microsoft render device loopback](https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording), [Microsoft process loopback](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/), [ducking](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessionmanager2-registerducknotification), [session identity](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiovolumeducknotification-onvolumeducknotification), [whisper.cpp](https://github.com/ggml-org/whisper.cpp).

In 0.1.13 the panel starts in the reading view. Controls contains source, context, profile and audio/ASR counters. A confirmed capture goes back to reading; Stop stays visible. Notices distinguish no packets, silence, input below threshold and an engine still processing. Monitor start errors are visible even with the dashboard off. [Teams and diagnosis](TEAMS-DIAGNOSTICS.md). The problem of the reported call has not been reproduced.

In 0.1.14 a summary was an explicit action after Stop on the kept text, and the IT/EN translation used the last completed sentence; both have since been removed from the UI. Context from a local UTF-8 TXT/Markdown file, preview and saving text are manual. The text request has a Stop and a time limit, without turning on the listening indicator. Long jobs can use several text samples and quota. [Functions and boundaries](loops/features/README.md), [checks and loop status](loops/STATUS.md). The diagnostic field in Controls can be scrolled, also from the keyboard. The rendering of the new controls has not been observed on the desktop.

## Continuous reading — 0.1.21

The selection made to copy the transcript or the answer is kept when new words arrive, as long as the text's prefix stays the same. The selection suspends following the tail; text replaced or cut from the limited history can clear it. Text-only updates do not redo the layout of all controls. **Esc** in the native gesture also restores the desired size and the dashboard. [Evidence and limits of the interactions](loops/polish22/STATUS.md).
