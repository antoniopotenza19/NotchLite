# Trying NotchLite

## Start here

1. Download NotchLite-portatile.zip from the repository's Releases section.
2. Extract the whole folder.
3. Close any earlier NotchLite that is open, then double-click the new notchlite.exe. You do not need to install Rust.
4. The panel opens at the top centre of the monitor chosen in **Settings > Notch monitor** and, with **Tray only** on, does not appear in the taskbar or Alt-Tab. You can still reach it from the tray icon. The icon bar changes page; the section's name appears below the content. Ctrl+Tab and Ctrl+Shift+Tab change page outside the editors. If the bar does not fit, arrows and dots remain.
5. Escape shrinks the panel to the capsule. If you are typing, the first Escape cancels the editor. The capsule opens on hover; running the EXE again or using Open panel from the menu opens it persistently.

To exit, right-click the notch or the icon in the notification area, then choose **Exit**. If the icon is hidden, open the hidden icons next to the clock. The menu on the notch is new in 0.1.2 and still to be tested.

The initial profile turns on file shelf, tasks and focus timer. Settings is the last page and lets you enable the other modules already present. The advanced features in the roadmap are still to be built. The inherited interface is in English; the call and chat panels and the companion apps have Italian labels, given here with a translation.

User data stays in %APPDATA%/NotchLite and %LOCALAPPDATA%/NotchLite; the package does not turn on starting with Windows automatically. The executable's folder is portable, while the data follow these Windows folders.

## Chat and call panels

Preview 0.1.13 includes **Settings > Codex dashboard** and **Call assistant**, both off at first. The panels are anchored to the secondary monitor, at the top left and top right respectively. With several secondary monitors use **Assistant monitor**; without a valid secondary they do not fall back to the primary.

The bridge connects to a shared local Codex daemon, using the ChatGPT access of the official CLI. The server is already prepared on the development PC. In the panel you can enter the project folder, press **Nuova chat** (New chat) and then **Send**; new chats start read-only. **Avvia server locale** (Start local server) is for when the complete official package is installed but the server is off. For another PC: [preparing the server](CODEX-SHARED-SERVER.md).

Chats already open in the current Codex Desktop with its embedded server **remain separate**. Tokens and limits come from the server; RAM/CPU are totals of the observed processes, not costs per chat. Questions received get explicit replies; authorisations need a client connected to the same server. [Details and limits](CODEX-DASHBOARD.md).

For calls, prepare the engine with `tools/Setup-CallTranscription.ps1` (already done on the development PC), turn on **Call assistant**, check the app and choose **Trascrivi** (Transcribe) or **Trascrivi + AI** (Transcribe + AI). Audio stays local; in the second mode, suggestions arrive automatically through the compatible shared Codex server: [details and limits](CALL-LIVE.md). Stop ends listening and keeps the visible text. Detection starts nothing automatically. [Use and limits](CALL-ASSISTANT.md).

In the call panel press **Ingrandisci** (Enlarge) for the wide mode or **Compatto** (Compact) for the standard one. Drag the left edge, the bottom edge or the bottom-left corner for a custom size. The size is saved at the end of the gesture, without interrupting the modules. It is limited to the space below the notch and leaves room for the dashboard when open. **Non salvato** (Not saved) indicates a persistence error: press the button to retry.

Transcription 0.1.12: the setup offers Small CPU; for the GPU use `tools/Setup-CallTranscription.ps1 -Model turbo -Backend vulkan -Device 0 -Threads 4`. Check the device on your PC. The setup does not listen: Stop and a new confirmation apply the profile. The panel shows the session's profile and the AI model returned by the server. Read CALL-TRANSCRIPTION.md for provenance, resources and limits.

Call panel 0.1.13: the Lettura (Reading) view is dedicated to transcript and suggestions. Press Controlli (Controls) to choose source, context and Trascrivi/Trascrivi + AI. Confirming goes back to reading; Stop remains available. The glass frame needs a compatible Windows 11 with transparency on; the text stays opaque. If text is missing see TEAMS-DIAGNOSTICS.md: no real Teams call was used in the tests.

## Tray and screen capture

**Tray only** and **Exclude from capture** are on by default and can be changed from Settings or the tray menu. The second option asks for NotchLite's own windows to be left out of compatible captures; check the preview in your sharing app. If Windows refuses the request, the panel stays hidden: turn off Exclude from capture from the tray to get it back without exclusion. Changing the setting stops any listening in progress and requires a new confirmation. [Details](SCREEN-PRIVACY.md).

The --background mode starts only the capsule, which hides when Windows reports fullscreen or a presentation. A panel opened explicitly stays visible until it is shrunk; the graphics suspension then resumes the capsule's normal behaviour.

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
