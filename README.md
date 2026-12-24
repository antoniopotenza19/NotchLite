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
| Local call transcription, with optional AI suggestions | off | [Call assistant](docs/CALL-ASSISTANT.md), [local engine](docs/CALL-TRANSCRIPTION.md), [AI and manual bridge](docs/CALL-LIVE.md) |
| File exchange with Android and iPhone over the LAN | off | [Phone link](docs/PHONE-SHARE.md), [companion apps](docs/COMPANION.md) |
| Desktop clock | off | [Desktop clock](docs/DESKTOP-CLOCK.md) |
| Music, weather, football and the other modules inherited from Ada | off | [Original README](docs/UPSTREAM-README.md) |

The chat and call panels open on a secondary monitor, at the top left and top right. Options for full external chat clients are compared in a [research note](docs/research/EXTERNAL-CHAT-OPTIONS.md).

Modules that are off are not built at startup. Turning on music, weather or football also turns on the network requests of the inherited code: song lyrics, forecasts and geolocation, and match results.

Settings, the phone page and the inherited pages are in English. The call and chat panels and the phone companion apps still have Italian labels; the guides quote them as they appear, with a translation.

## Using it

- **Double-click** `notchlite.exe` to open the panel and keep it open. Running it again reopens the existing instance.
- **Escape** goes back to the capsule. While you are editing, the first Escape closes the editor.
- **Hover** over the capsule to open it, and move away to close it.
- **Ctrl+Tab** and **Ctrl+Shift+Tab** change page when no editor is active. Settings is the last page.
- **Right-click** the notch or the tray icon for the menu with Exit.

**Tray only** and **Exclude from capture** are on by default. The first removes the button from the taskbar and Alt+Tab. The second asks Windows to leave NotchLite's own windows out of compatible captures. Hiding the button does not hide the content: check the preview in your call app before you share. [How it works and its limits](docs/SCREEN-PRIVACY.md).

## Status

This page and the `main` branch describe version 0.1.13. The newest download, the [0.1.40 preview](https://github.com/antoniopotenza19/NotchLite/releases/tag/v0.1.40-preview.1) with the interface in English, is built from the branch [agent/english-ui](https://github.com/antoniopotenza19/NotchLite/tree/agent/english-ui): its call panel differs from the one in these guides, and the package includes its own.

Version 0.1.13 is an experimental portable build for Windows x64 GNU, compiled in release mode with Rust 1.100.0. The suite has 174 passing tests; results and limits are in the [iteration record](docs/review/iteration-14/VALIDATION.json).

What has been checked, and what has not:

- **Interface.** Opening and navigation were observed in 0.1.2. The GUI, focus, real DPI and actual screen sharing of later versions still need hands-on testing.
- **Chats.** On a shared local Codex server with ChatGPT access, two clients saw the same chat, reply, completion and tokens. Chats already open in the server embedded in Codex Desktop stay separate: this link neither migrates nor controls them.
- **Transcription.** On a public Italian sample, the Turbo model cut word edits from 39/159 to 6/159 compared with Base. That is not a test on a Discord call. [Comparison and resources](docs/review/iteration-13/TRANSCRIPTION.md).
- **Teams.** A reported call without transcription has not been reproduced. The panel now shows monitor errors and missing or silent audio. [Diagnostics](docs/TEAMS-DIAGNOSTICS.md).
- **Phone.** The protocol has tests; the GUI and real phones are still to be tried. An iPhone needs a signed build. Bluetooth is not implemented.
- **Memory.** The [0.1.13 sample](docs/PERFORMANCE-0.1.13.md) covers the idle UI only, not an active transcription or AI call. [All measurements](docs/PERFORMANCE.md).
- **Desktop.** The clock is a first experimental module. Bar or dock, coordinated wallpaper, glass and other widgets are not implemented. [The full desktop goal](docs/DESKTOP-EXPERIENCE.md).

Inherited features are code present in the base, not features certified on your PC. Logo and artwork still come from Ada and from the components listed in NOTICE.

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

The review records under `docs/review/` and the team notes are kept as written, in Italian.

The two figures are diagrams, not screenshots. [build_figures.py](tools/figures/build_figures.py) reads the navigation dimensions from `src/navigation.rs`. The embedded typeface is a subset of [Archivo](https://github.com/Omnibus-Type/Archivo) ([SIL Open Font License](tools/figures/archivo-OFL.txt)).

## Provenance and license

Base: Ada, revision `5a1e17f040672a71685872b1b234e01d02a47bb5`. The Apache-2.0 license is kept, along with LICENSE, NOTICE and the original README in [docs/UPSTREAM-README.md](docs/UPSTREAM-README.md). Modified files carry a notice; the initial diff is in `docs/initial-changes.patch`. The licenses of the Rust dependencies are in [licenses/rust](licenses/rust/README.md).

The project preserves Ada's provenance and Git history. It contains no NotchPixel code or assets.
