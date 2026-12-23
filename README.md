<p align="center">
  <img src="docs/assets/banner.svg" alt="NotchLite: a notch for Windows, front view of the monitor and detail of the open panel" width="100%">
</p>

# NotchLite

A simple, light notch for Windows: a file shelf, a task list and a focus timer at the top of the screen, with optional modules you switch on only if you need them.

NotchLite is an experimental fork of [Ada Notch](https://github.com/Yemresalcan/ada-notch), with a minimal default profile and fixes to reliability and validation. Most of the code is still the original: this is not a full rewrite. The name and visual identity are provisional. The features publicly described by NotchPixel are the reference for where it is heading.

[Download the portable preview](https://github.com/antoniopotenza19/NotchLite/releases) · [How to try it](docs/TRY-IT.md) · [Roadmap](docs/ROADMAP.md)

<p align="center">
  <img src="docs/assets/navigation-geometry.svg" alt="Geometry of the navigation bar with four pages, dimensions in DIP" width="100%">
</p>

## What it does

| Module | At first start | Guide |
| --- | --- | --- |
| File shelf, task list, focus timer | on | [Try it](docs/TRY-IT.md) |
| Four colour presets and an icon bar | on | [Appearance](docs/APPEARANCE.md), [navigation](docs/MODERN-NAVIGATION.md) |
| Choice of monitor for the notch and the panels | on | [Monitors](docs/MONITORS.md) |
| Tray only, exclusion from screen capture | on | [Screen privacy](docs/SCREEN-PRIVACY.md) |
| Codex chat dashboard | off | [Dashboard](docs/CODEX-DASHBOARD.md), [shared server](docs/CODEX-SHARED-SERVER.md) |
| Local call transcription, with optional AI answers on command | off | [Call assistant](docs/CALL-ASSISTANT.md), [local engine](docs/CALL-TRANSCRIPTION.md), [AI on command](docs/CALL-LIVE.md), [C++ call in English](docs/CPP-CALL.md) |
| File exchange with Android and iPhone over the LAN | off | [Phone link](docs/PHONE-SHARE.md), [companion apps](docs/COMPANION.md) |
| Desktop clock | off | [Desktop clock](docs/DESKTOP-CLOCK.md) |
| Music, weather, football and the other modules inherited from Ada | off | [Original README](docs/UPSTREAM-README.md) |

The chat and call panels open on a secondary monitor, at the top left and top right; the call panel can be dragged to any screen. Options for full external chat clients are compared in a [research note](docs/research/EXTERNAL-CHAT-OPTIONS.md).

Modules that are off are not built at startup. Turning on music, weather or football also turns on the network requests of the inherited code: song lyrics, forecasts and geolocation, and match results.

The whole interface is in English, including the call and chat panels and the phone companion apps. The AI answers in the language of the call: Italian stays available as a session language.

## Using it

- **Double-click** `notchlite.exe` to open the panel and keep it open. Running it again reopens the existing instance.
- **Escape** goes back to the capsule. While you are editing, the first Escape closes the editor.
- **Hover** over the capsule to open it, and move away to close it.
- **Ctrl+Tab** and **Ctrl+Shift+Tab** change page when no editor is active. Settings is the last page.
- **Right-click** the notch or the tray icon for the menu with Exit.

**Tray only** and **Exclude from capture** are on by default. The first removes the button from the taskbar and Alt+Tab. The second asks Windows to leave NotchLite's own windows out of compatible captures. Hiding the button does not hide the content: check the preview in your call app before you share. [How it works and its limits](docs/SCREEN-PRIVACY.md).

## Status

This page describes version 0.1.40, the first preview with the whole interface in English. Download it from the [0.1.40 preview](https://github.com/antoniopotenza19/NotchLite/releases/tag/v0.1.40-preview.1). Previews up to 0.1.36 have Italian labels in the call and chat panels.

Version 0.1.40 is an experimental portable build for Windows x64 GNU, compiled in release mode with Rust 1.100.0. The suite has 318 passing tests.

What has been checked, and what has not:

- **Interface.** Opening and navigation were observed in 0.1.2. The GUI, focus, real DPI and actual screen sharing of later versions still need hands-on testing.
- **Chats.** On a shared local Codex server with ChatGPT access, two clients saw the same chat, reply, completion and tokens. Chats already open in the server embedded in Codex Desktop stay separate: this link neither migrates nor controls them.
- **Transcription.** On a public Italian sample, the Turbo model cut word edits from 39/159 to 6/159 compared with Base. That is not a test on a Discord call. [Comparison and resources](docs/review/iteration-13/TRANSCRIPTION.md).
- **Teams.** A reported call without transcription has not been reproduced. The panel shows monitor errors and missing or silent audio, and offers the whole Teams app or an audio output as explicit sources. [Diagnostics](docs/TEAMS-DIAGNOSTICS.md).
- **Phone.** The protocol has tests; the GUI and real phones are still to be tried. An iPhone needs a signed build. Bluetooth is not implemented.
- **Memory.** The [0.1.13 sample](docs/PERFORMANCE-0.1.13.md) covers the idle UI only, not an active transcription or AI call. [All measurements](docs/PERFORMANCE.md).
- **Desktop.** The clock is a first experimental module. Bar or dock, coordinated wallpaper, glass and other widgets are not implemented. [The full desktop goal](docs/DESKTOP-EXPERIENCE.md).

Inherited features are code present in the base, not features certified on your PC. Logo and artwork still come from Ada and from the components listed in NOTICE.

## Preview history

The loop records linked here are kept as written, in Italian, and quote the labels those previews had.

- **0.1.40**: the call and chat panels, the phone companions and the guides are in English. An Italian call still gets its answers in Italian. Behaviour is the same as 0.1.39. 318 tests and a release build passed.
- **0.1.39**: the reading view stays steady while you resize it, and a reader scrolled to the end keeps the end visible. 318 tests and a release build passed. [Checks and limits](docs/loops/resize39/STATUS.md).
- **0.1.36**: Controls and reader share the graphite surface: values at 16 DIP, soft fields without nested frames and a single primary confirmation. Frameless shell, consent, Stop and complete text are kept. [Comparison and checks](docs/loops/premium36/STATUS.md).
- **0.1.35**: call shell rebuilt without the resizable frame style in normal graphite. Dragging and resizing are handled by the panel; Esc and cancellation restore position and preferences. Switching to Controls during a gesture was also fixed. [Native checks and compositor limits](docs/loops/shell35/STATUS.md).
- **0.1.34**: DWM frame disabled in normal graphite, underlined focus and truly transparent corners in the previews. The earlier check ignored the pixels outside the rounded region: BMP and PNG are now verified there too. [Result and limits](docs/loops/border34/STATUS.md).
- **0.1.33**: call reader redesigned on Mobbin references: answer on the graphite surface, metadata without a filled badge and compact footer. Fixed the title of the expanded question and the transcript lines at the minimum size. [Renders, references and checks](docs/loops/reader33/STATUS.md).
- **0.1.32**: outer graphite outline removed; more conservative recomposition of the segments; AI preparation reused for later requests in the same call, on explicit action and for at most 60 seconds. [Checks, times and limits](docs/loops/precision32/STATUS.md).
- **0.1.31**: answer in the foreground and expandable reviewed question in the graphite panel; native **Call / Coding / Focus** actions; optional, temporary Whisper glossary. Added a [finite test bench](benchmarks/loop34/README.md) with fixed fixtures, baseline/glossary comparison and AI only on explicit request, at most 3 useful sends.
- **0.1.24**: call panel redesigned in the approved 560×360 DIP shape, with a real rounded outline, a single graphite surface and only **Answer/Stop** in the reading view. Summarise, Export and translations removed. Capture takes priority over the catalogue, 200 ms render buffer requested and limited normalisation for weak inputs. 256 tests and a release build passed. [Checks and limits](docs/loops/capsule23/STATUS.md), [approved concept](docs/design/call-capsule23/approved-concept.png).
- **0.1.21**: fixed stale events of the shrink timer and cancellation of the call panel's gestures, including the linked dashboard. The live text selection stays when the prefix does not change; new segments do not force scrolling while you select. 246 tests and a release build passed, with an independent review. [Record and limits](docs/loops/polish22/STATUS.md).
- **0.1.20**: the notch goes back to compact when the mouse leaves and expands on hover or click; editors and dragging stay protected. The call panel is dragged by its title, also between the primary and secondary monitor, and remembers the choice. 237 tests and a release build passed. [Checks](docs/loops/float21/STATUS.md).
- **0.1.19**: movable graphite panel with the system font **Segoe UI Variable Text**, a 16 DIP reading body, opaque editors and a fallback that respects high contrast, transparency and energy saver. The position is saved at the end of the gesture in a separate file. [233 local tests and limits](docs/loops/glass20/STATUS.md).
- **0.1.18**: **Audio output · device name** as a source, for headphones or speakers, even without an active Teams session. A real 12-second check on the output chosen by the user received PCM above digital silence, without saving audio, opening the microphone or invoking ASR/AI. It does not test headphones, Teams calls or transcription accuracy. [Checks](docs/loops/output19/STATUS.md), [counters](docs/loops/output19/OUTPUT-LEVEL.json).
- **0.1.17**: **Microsoft Teams · whole app** as an explicit source when the exact one stays silent. The cause of the reported call remains to be demonstrated. [Procedure and limits](docs/TEAMS-DIAGNOSTICS.md), [record](docs/loops/teams18/STATUS.md).
- **0.1.16**: answers only on command, in place of the automatic suggestions of 0.1.10. [Checks](docs/loops/manual17/STATUS.md), [ASR comparison](docs/loops/cpp16/STATUS.md).
- **0.1.14**: development cycle on separate branches for transcription, AI speed and text tools. [Record](docs/loops/STATUS.md), [how the loops are organised](docs/loops/README.md).

## What changed from Ada

- Its own executable, `notchlite.exe`, with window identity, mutex, startup entry and data folders separate from Ada.
- First start with a minimal notch, the Graphite preset and no mascot. The initial profile is written only if the settings file is missing; existing configurations are kept.
- The mascot's 500 ms timer runs only when the mascot is on.
- The requested transition interval went from 1 to 16 ms. This is not a measure of the actual frame rate.
- Since 0.1.2, the initial profile is written without partial files or overwrites, rendering is suspended while fullscreen hides the capsule, and text pasting is limited in the fields.
- The general check every second remains and, with music on, so do the inherited media workers and animations. The program does not promise zero CPU.

## Building

The portable package does not need Rust. To rebuild you need Windows x64, Rust and a C compiler for ring: either the MSVC toolchain with the Windows SDK, or GNU with a complete MinGW. The UI does not need an embedded browser.

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\notchlite.exe
```

The last command starts the app by hand. Starting with Windows remains a manual choice.

NotchLite keeps its data here:

- `%APPDATA%\NotchLite\settings.txt`: settings.
- `%APPDATA%\NotchLite`: lists and calendar.
- `%LOCALAPPDATA%\NotchLite`: cache and file shelf.

## Measuring

Open the built app, let it settle and find its process ID:

```powershell
Get-Process notchlite | Select-Object Id
.\tools\Measure-Notch.ps1 -TargetProcessId 1234 -Label idle -OutputDirectory .\measurements
```

Replace 1234 with the actual ID. The script only watches that process: it neither starts nor closes it. It writes CSV and JSON with private memory, working set, normalised CPU, threads and handles. It does not directly measure GPU memory or visual latency. Targets and scenarios are in [PERFORMANCE.md](docs/PERFORMANCE.md).

## Development

[AGENTS.md](AGENTS.md) links the [team](team/DEVELOPMENT.md), the local Ponytail skills and the [Update-CodeGraph.ps1](tools/Update-CodeGraph.ps1) script. Graphify builds a local AST map of the sources; Ponytail guides implementation and review. They are development tools and add no dependencies to the app process. See also [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md).

The records under `docs/review/`, `docs/loops/` and `docs/design/` and the team notes are kept as written, in Italian.

The two figures are diagrams, not screenshots. [build_figures.py](tools/figures/build_figures.py) reads the navigation dimensions from `src/navigation.rs`. The embedded typeface is a subset of [Archivo](https://github.com/Omnibus-Type/Archivo) ([SIL Open Font License](tools/figures/archivo-OFL.txt)).

## Provenance and license

Base: Ada, revision `5a1e17f040672a71685872b1b234e01d02a47bb5`. The Apache-2.0 license is kept, along with LICENSE, NOTICE and the original README in [docs/UPSTREAM-README.md](docs/UPSTREAM-README.md). Modified files carry a notice; the initial diff is in `docs/initial-changes.patch`. The licenses of the Rust dependencies are in [licenses/rust](licenses/rust/README.md).

The project preserves Ada's provenance and Git history. It contains no NotchPixel code or assets.
