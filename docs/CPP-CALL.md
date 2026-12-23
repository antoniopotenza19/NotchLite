# Preparing a technical C++ call in English

To capture what you hear, you can choose **Audio output · name** in Controls: it includes all apps on that device, without the microphone. [Use and level check](loops/output19/STATUS.md).

Preview 0.1.18 keeps the language and the answer on command of 0.1.16 and adds a wider, explicit Teams choice with level diagnosis. The installed ASR model and the AI provider are not replaced by this flow.

1. Turn on **Settings > Call assistant** and open **Controls**.
2. Choose the call's app. The menu lists the apps with an available audio session; detection does not start listening. Teams and Discord use the same process-loopback path: the panel appearing does not by itself prove that audio samples arrive.
3. In the menu next to the source choose **EN · English** for the new session.
4. If useful, import a UTF-8 TXT/Markdown file through **Import**, then check the preview. At most 2048 bytes. `docs/cpp/CPP-CALL-CONTEXT.txt` contains a C++ reminder in English without personal data.
5. Press **Transcribe + AI**. This confirms capture and grants the AI permission; it does not yet start an AI worker, a server or any sending. **Transcribe** alone leaves the AI off.
6. Let the question finish, then press **Answer** or **Ctrl+Caps Lock**. The controller collects the samples already delivered to `AudioMonitor`, seals the portion and waits for all its ASR segments to complete before sending it to the AI. The boundary is not a measure of the hardware instant of the key.
7. Read **Question reviewed:** and **Suggested answer:**. The AI must cautiously correct only evident errors; it may propose a clarification if the text is ambiguous. The original stays in the transcript. New sentences keep accumulating for the next send, even during generation.
8. A second send during the work is ignored. If an error appears, press **Answer** again to retry the same sealed question. **Stop** cancels audio and requests; to change language or source confirm a new session after Stop. Closing the panel stops the work.

Before the technical call check that text arrives with **Transcribe**. If Teams is audible but the exact source is silent, press **Stop** and choose **Microsoft Teams · whole app**, when available, then confirm **Transcribe** again. It is the subtree of a verified Teams ancestor and its children; it can contain other sounds produced by those processes. The option does not appear if the chain cannot be verified and is never chosen automatically. Two entries with the same PID and the same scope do not change the filter. When the transcript arrives, Stop and a new **Transcribe + AI** confirmation enable answers on command. [Diagnosis and counters](TEAMS-DIAGNOSTICS.md).

The shortcut is registered only with a confirmed AI session and a visible panel; it also works while you use the call app. A conflict leaves **Answer** available and produces a notice. Hiding or minimising the panel, or Stop, withdraws the shortcut. While waiting for ASR or for the AI answer, button and key do not send a second question.

| Choice | Transcription | Answer on command |
| --- | --- | --- |
| Profile | Language of the existing local profile | Language derived from that profile |
| IT · Italiano | Italian | Italian |
| EN · English | English | English |
| Auto | Detection by the local engine | Language of the question |

For a conversation certainly in English use **EN · English**. Short or mixed sentences and programming terms can make automatic detection ambiguous. The choice stays in memory between Stop and a new call; at restart it goes back to **Profile**. It does not rewrite the runtime or change the installed model. The imported context helps to interpret the text after the explicit send; it is not an acoustic dictionary for Whisper. Code in the answers is not executed. The summary and translation actions of earlier previews are no longer in the UI.

Capture concerns the output of the chosen app and its child processes, without a microphone or a fallback to the whole system's audio. It does not separate people: if the app plays your audio or receives a remote echo, these can be transcribed. A browser can also include other tabs.

The question buffer is limited to 16 KiB UTF-8 or 256 ASR units. On overflow, Stop and a new session avoid sending an incomplete question. The wait for ASR completion expires after 45 seconds; the AI job has an 85-second limit. These are operating limits, not a promise of an answer within two seconds. The service may consume several samples to process a long question.

The backend uses the shared local Codex server with ChatGPT access already configured. It needs a compatible version and available quota; it does not connect to the chats of the server embedded in Desktop. Actual model, requests and available metrics appear in Controls. See [connection](CODEX-SHARED-SERVER.md), [AI path](CALL-LIVE.md), [Teams diagnosis](TEAMS-DIAGNOSTICS.md).

Status and limits of 0.1.17 are in [teams18/STATUS.md](loops/teams18/STATUS.md). The checks of 0.1.16 remain historical in [manual17/STATUS.md](loops/manual17/STATUS.md). The earlier ASR comparison remains in [cpp16/STATUS.md](loops/cpp16/STATUS.md). Synthetic tests and replays do not certify a real Teams/Discord call or that the shortcut works on the desktop.
