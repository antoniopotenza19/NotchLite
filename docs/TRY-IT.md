# Trying NotchLite

## Start here

1. Download NotchLite-portable.zip from the repository's Releases section, or the artifact **NotchLite-portable-windows-x64** of the [CI](https://github.com/antoniopotenza19/NotchLite/actions) run for the commit you want. Check version and commit: the English interface starts with 0.1.40, and the previews up to 0.1.36 have Italian labels in the call and chat panels.
2. Extract the whole folder.
3. Close any earlier NotchLite that is open, then double-click the new notchlite.exe. You do not need to install Rust.
4. The panel opens at the top centre of the monitor chosen in **Settings > Notch monitor** and, with **Tray only** on, does not appear in the taskbar or Alt-Tab. You can still reach it from the tray icon. The icon bar changes page; the section's name appears below the content. Ctrl+Tab and Ctrl+Shift+Tab change page outside the editors. If the bar does not fit, arrows and dots remain.
5. Escape shrinks the panel to the capsule. If you are typing, the first Escape cancels the editor. The capsule opens on hover; running the EXE again or using Open panel from the menu opens it persistently.

To exit, right-click the notch or the icon in the notification area, then choose **Exit**. If the icon is hidden, open the hidden icons next to the clock. The menu on the notch is new in 0.1.2 and still to be tested.

The initial profile turns on file shelf, tasks and focus timer. Settings is the last page and lets you enable the other modules already present. The advanced features in the roadmap are still to be built. The whole interface is in English; an Italian call still gets its answers in Italian.

User data stays in %APPDATA%/NotchLite and %LOCALAPPDATA%/NotchLite; the package does not turn on starting with Windows automatically. The executable's folder is portable, while the data follow these Windows folders.

## Chat and call panels

This branch includes **Settings > Codex dashboard** and **Call assistant**, both off at first. The panels start on the secondary monitor: dashboard at the top left and call at the top right. The call panel can then be dragged by its title, also onto the primary, and remembers the chosen screen. With several secondary monitors use **Assistant monitor**; the automatic layout does not fall back to the primary: moving the call there is a manual choice.

The bridge connects to a shared local Codex daemon, using the ChatGPT access of the official CLI. The server is already prepared on the development PC. In the panel you can enter the project folder, press **New chat** and then **Send**; new chats start read-only. **Start local server** is for when the complete official package is installed but the server is off. For another PC: [preparing the server](CODEX-SHARED-SERVER.md).

Chats already open in the current Codex Desktop with its embedded server **remain separate**. Tokens and limits come from the server; RAM/CPU are totals of the observed processes, not costs per chat. Questions received get explicit replies; authorisations need a client connected to the same server. [Details and limits](CODEX-DASHBOARD.md).

### Starting a call

For calls, prepare the engine with `tools/Setup-CallTranscription.ps1` (already done on the development PC), turn on **Call assistant**, check the source in **Controls** and choose **Transcribe** or **Transcribe + AI**. The second choice grants the AI permission: transcription continues without starting an AI worker, a server or any request until you press **Answer** or **Ctrl+Caps Lock**. The source can be a process or an **Audio output** chosen explicitly. The first stays limited to the app and its children; the second includes all apps played on the chosen output. The microphone is excluded in both. Your own audio played back or a remote echo can still appear.

To use what Windows plays in the headphones, open the **Call assistant** panel by hand, then **Controls**. If listening is active press **Stop** first. In the same menu as the apps choose **Audio output · device name**, even when Teams has no active sessions, and confirm **Transcribe** first. Check that the device really is the output used by the call: NotchLite does not move Teams audio and does not change the default outputs. The mode also includes sounds from other apps on that device. After Stop you can confirm **Transcribe + AI**; **Answer / Ctrl+Caps Lock** remains the command that sends the question.

Consent refers to the ID of the chosen device, not to a name or to the default role to follow. A rename does not select another device; a change of default does not redirect the capture. Disconnection, an error or Stop interrupt the work and need a new consent; if the output is no longer available you must explicitly choose one that is. There is no automatic fallback from the per-app modes to the output mode. [Level check without transcription](TEAMS-DIAGNOSTICS.md).

With Teams, the first source offered remains the exact process. If the other person speaks clearly but the capture is silent, press **Stop**, open **Controls** and choose **Microsoft Teams · whole app**, if present. Confirm **Transcribe** first to check that text arrives; after Stop you can confirm **Transcribe + AI**. No change is automatic. The variant includes a verified Teams ancestor and its children, with any other content played by those processes; it does not open the microphone or the Windows mix. Two entries with the same PID and the same scope have the same filter, even if they represent different native sessions. [Teams diagnosis](TEAMS-DIAGNOSTICS.md).

In **Controls**, the diagnosis shows the source and PCM maxima since consent, the packets and how many Windows reported as silent. It stays in memory after Stop, until the next consent, without keeping an audio recording. The source meter is sampled every two seconds and can miss short words; levels do not recognise who is speaking and do not measure ASR accuracy. [Status of 0.1.18](loops/output19/STATUS.md). The first real level check, after the user's explicit choice, lasted about 12 seconds: 1198 packets, 191649 samples and PCM peak 3977/32768, with no packets flagged SILENT. It saved no audio and used no microphone, transcription, AI or GUI; it is not a test of a Teams call or of headphones. [Level report](loops/output19/OUTPUT-LEVEL.json).

### Asking for an answer

After **Answer**, the panel completes the ASR of the captured portion, then shows the reviewed question and the suggested answer, keeping the original transcript. The boundary includes the samples already delivered to `AudioMonitor` when the command is processed, not the exact hardware instant of the key. New sentences keep accumulating for the next send, even while the AI generates; a second send during the work is ignored. On error, **Answer** explicitly retries the same sealed question. **Stop** cancels listening and the AI request, leaving the text already visible.

The shortcut is available with a visible panel and a confirmed **Transcribe + AI** session; you do not need to bring the panel to the foreground. If the key is taken, a notice tells you to use **Answer**. Hiding or minimising the panel, or Stop, withdraws the shortcut. The question buffer is limited to 16 KiB UTF-8 or 256 ASR units: on overflow press Stop and confirm a new session; no incomplete text is sent. ASR wait up to 45 seconds, AI job up to 85 seconds: these are not guaranteed response times. [Use and limits](CALL-ASSISTANT.md), [AI path](CALL-LIVE.md), [status of the checks](loops/manual17/STATUS.md). Detection starts nothing automatically.

For a technical call in English open **Controls**, choose the source and **EN · English**, import the C++ context if useful, then **Transcribe + AI**. The EN choice acts on transcription and on answers on command; then press **Answer** at the end of the question. See [CPP-CALL.md](CPP-CALL.md).

### Moving and resizing

In the call panel drag the **Call assistant** title to move it, also between the primary and secondary monitor, below the notch. **Assistant monitor** remains the choice for the initial anchoring. Simply moving it keeps transcription and AI active. The relative position in DIP and the monitor are saved at the end of the gesture in `call-panel-position.json`, separate from the settings and from the size. A **double-click on the title** restores the anchoring at the top right; if there is not enough space, the manual position is kept with a notice. **Enlarge/Compact** and the left/bottom edges keep resizing. In manual position you can overlap the panel and the dashboard; **Not saved** lets you retry saving by pressing the button. [Appearance and position](APPEARANCE.md).

In 0.1.21, **Esc** during a native gesture keeps the desired size and also restores the dashboard changed by the resize. When you select transcript or answer text to copy it, the arrival of new words keeps the selection if the prefix stays identical; while you select, it does not follow the tail automatically. If the selected part was replaced or removed from the limited history, the selection is cleared. These rules have regression tests on the code, not a desktop test.

0.1.19 aligns the call panel with the notch using **Segoe UI Variable Text** and separate roles for body, controls, title and labels. The frame can use DWM glass in Graphite; the editors stay opaque and the fallback respects high contrast, transparency off and energy saver. No fonts to download, dependencies or timers are added. Dragging keeps the same top-level window and its request for exclusion from captures. Rendering and real sharing are still to be tested.

### The panel in detail

Reopen NotchLite from the usual icon and open Call assistant. At rest, **Set up listening** only opens Controls; the three dots in the header open them too. Check **Audio output · the device you are using**, the **Auto** language for mixed speech, then start **Transcribe + AI** to enable manual requests. While listening press **Answer** or **Ctrl+Caps Lock**; **Stop** ends it. The **Transcribe** mode leaves the AI off. No answers start automatically.

The reading view keeps the initial 560×360 DIP shape; Controls grows temporarily up to 560×440 DIP to hold the two session fields. A narrow reader widens temporarily up to 520 DIP for the settings, keeping the saved size. **Details** expands the diagnostics in the same panel; **Collapse** brings back the context. The back arrow reopens the reading view. The native selectors are drawn in graphite; the reader avoids fixed light scrollbars. The size command stays in the header. The images of the new cycle are native renders with synthetic text, distinct from the original concept; no desktop or real call was used for this check.

The answer uses a dedicated plane and larger text; the live transcript stays below. **Show question** expands the complete original AI text, also available for selection and copying. An unknown AI format stays entirely visible. In Controls, source and context are grouped. At rest, Ignore and the two explicit starts are visible; while listening or processing, Stop remains. The optional field does not insert example text into the data sent. Locked states keep the source's name readable; the full label stays in Details.

In Controls you find **Optional terms**: at most 512 UTF-8 bytes, for names or specific terminology. It is an experimental hint for Whisper: it can also change correct words. Left empty it keeps the previous command; with terms it also enables a limited context of 224, which the engine needs to use the prompt. It is neither a new model nor a guarantee of precision. It can be edited only at rest and is cleared by Stop, without being saved. The **Optional context** field stays separate. [Test bench with fixed clips and limits of the measurements](https://github.com/antoniopotenza19/NotchLite/blob/v0.1.40-preview.1/benchmarks/loop34/README.md).

Transcription 0.1.12: the setup offers Small CPU; for the GPU use `tools/Setup-CallTranscription.ps1 -Model turbo -Backend vulkan -Device 0 -Threads 4`. Check the device on your PC. The setup does not listen: Stop and a new confirmation apply the profile. The panel shows the session's profile and the AI model returned by the server. Read CALL-TRANSCRIPTION.md for provenance, resources and limits.

The glass frame needs a compatible Windows 11 with transparency on; the text stays opaque. If text is missing see TEAMS-DIAGNOSTICS.md: no real Teams call was used in the tests.

Summary, export and translations of the earlier previews were removed from the UI. **Controls > Import** remains for a local UTF-8 TXT/Markdown file of up to 2048 bytes: importing does not send text, the AI request starts only with **Answer**. The records under `docs/loops/features` describe historical functions.

### What changed in the latest previews

- **0.1.33**: the reader shows answer and transcript directly on the graphite background, with the same margins. The language stays in the bar without a filled badge; **Show question** and Stop have a text treatment, while Answer uses a narrower button. When the question is expanded the title becomes **Full response**; **Answer only** goes back to the suggested text. Copying and selection stay native. At the minimum size the transcript keeps two complete lines; longer texts can be scrolled. Controls, sources and starts keep their previous behaviour. [References and native checks](loops/reader33/STATUS.md).
- **0.1.32**: the graphite panel no longer draws the outer outline; high contrast keeps the accessibility border. After a manual answer, only the technical AI preparation can stay ready for 60 seconds in the same call and mode. Press **Answer** again to send a new complete question: the context is new and listening continues. No question is sent during the wait. **Stop**, an error, a source/mode change or expiry discard the preparation; the first request then starts normally. The recomposition avoids some repetitions in overlapping segments without automatically correcting words or identifiers. [Checks and limits](loops/precision32/STATUS.md).
- **0.1.31**: the footer of the expanded notch shows **Call / Coding / Focus / ⋯**. Call only opens Call assistant; Coding asks you to choose a local folder the first time and opens it on later clicks; Focus opens the existing page if enabled. «⋯» or **Ctrl+K**, with the notch focused and outside the editors, opens the native menu and lets you change the Coding folder. The choice starts no code, timer, capture or AI request. While listening, menu and Coding require Stop first to keep the audio queue free; Call and Focus remain available.
- **0.1.30**: chooses **GPT-6.2 Sol, Fast and light reasoning** for the call from the account's catalogue. It prefers Fast on compatible Sol models; GPT-6.1 Sol is the alternative if the new model is not available. Standard is requested explicitly only if Fast is not advertised. Model, tier and effort must be confirmed by the server before any call text is sent. The task's details show model and speed. Fast consumes more of the subscription's quota; it does not change Codex's global settings and does not use an API key. [C++ checks and measured times](loops/fast-coding28/STATUS.md).
- **0.1.29**: shows the real cause of an error directly in the answer area. If Codex returns `Retry-After`, a countdown appears and **Answer** stays locked until it expires, even after Stop or a new session. When it expires an explicit click is needed: nothing is sent automatically. A saturated service is distinguished from the subscription's limits. The intermediate notes of long questions can exceed the 512-byte compression target: they are kept intact up to 4096 bytes and split again before sending, within the overall limits. [Checks and limits](loops/ai-reliability27/STATUS.md).
- **0.1.27**: adds **Answer in the open notch**: during a confirmed **Transcribe + AI** session, hover over the notch and use the button in the header. The click, the button in the panel and **Ctrl+Caps Lock** seal the same question, clear the visible transcript at once and wait for the ASR results up to the boundary before sending to the AI. The following words appear in the new transcript while the answer is prepared. During the work the button shows **Wait…**; an error lets you retry the same question without erasing the new one. The short original text stays in memory to remove audio overlaps; nothing is sent automatically. [0.1.27 checks](loops/respond26/STATUS.md).
- **0.1.26**: redesigns the inside of reading and Controls: answer in the foreground, optional context visible and commands according to the state. Replace it only when the copy in use is closed; it does not close the app automatically. ASR model/runtime, settings and saved layouts are kept. [Current checks and limits](loops/interior25/STATUS.md); [earlier 0.1.25 record](loops/fidelity24/STATUS.md).

In an earlier cycle, on the development PC the closed copy was updated from 0.1.18 to **0.1.19** with verified backup and hashes. Settings, Whisper profile and layout files already present kept the same fingerprints; the GUI was not started. Earlier updates remain in the [0.1.18 record](loops/output19/STATUS.md); build and limits of that cycle are in the [0.1.19 record](loops/glass20/STATUS.md). This local operation does not automatically update other PCs.

## Tray and screen capture

**Tray only** and **Exclude from capture** are on by default and can be changed from Settings or the tray menu. The second option asks for NotchLite's own windows to be left out of compatible captures; check the preview in your sharing app. If Windows refuses the request, the panel stays hidden: turn off Exclude from capture from the tray to get it back without exclusion. Changing the setting stops any listening in progress and requires a new confirmation. [Details](SCREEN-PRIVACY.md).

The --background mode starts the capsule. A panel opened from the executable or the tray now also goes back to compact when you do not use it: after an initial 3 seconds, or 250 ms after the mouse leaves. Hover and click expand it; keyboard, editors and dragging keep the protections described in [Appearance](APPEARANCE.md). The fullscreen suspension keeps the capsule's behaviour.

## Appearance and clock

Since 0.1.5 the first row of Settings, **Appearance**, cycles through Original, Graphite, Midnight and Rose and saves the choice. A new profile starts from Graphite; an existing profile without this entry keeps Original. The change concerns only NotchLite: it applies no Windows themes or wallpapers. See [APPEARANCE.md](APPEARANCE.md).

0.1.4 adds **Desktop clock**, off by default. When you want to test it, turn it on in Settings and go back to the desktop to see it: the first version hides when another app is active. The same switch turns it off. Fixed position on the primary monitor, 24-hour time and local date. It is an experimental module not yet started in the GUI; see [DESKTOP-CLOCK.md](DESKTOP-CLOCK.md).

This build is prepared with tests and compilation from the command line. At the user's request, the GUI of the presets and the widget is not opened during preparation. Rendering and interaction still need checking.

## Phone

Preview 0.1.6 adds **Phone link (LAN)**, off at first: turn it on in Settings, open the Phone page, choose the network and press **Start QR pairing**. Use the [Android/iPhone companion](COMPANION.md) to read the QR, compare the codes and approve on the PC. To receive a file you must accept it on the PC; to send one, select the Phone page and drag in a single file. At most 256 MiB per file. **Disconnect** ends the session. [Protocol and limits](PHONE-SHARE.md). The QR does not install the iPhone companion, which needs Apple signing. Bluetooth is not implemented.

## Diagnostics without windows

- `notchlite.exe --privacy-check` only reads the Windows version and DWM, without creating windows or testing capture.
- `notchlite.exe --codex-check` only checks local metadata.
- `notchlite.exe --codex-connect-check` opens the real bridge and reads account and quotas, without sending messages.
- `--codex-server-start` explicitly requests a persistent start of the daemon.

None of these commands opens the graphical app or changes NotchLite's preferences.
