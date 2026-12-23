# Features and gradual development

Functional reference: [official NotchPixel site](https://notchpixel.com/), consulted on 23 November 2026. This is a reading of the public descriptions; the NotchPixel app was not tried. The features listed here are requirements of our product, not a promise of full compatibility.

| Desired feature | Status in the local base | Step needed |
|---|---|---|
| Compact notch that expands on hover | Inherited code | Test input, focus and screens |
| Music controls and synced lyrics | Inherited code, off in the initial profile | Test media sessions, limit cache and workers |
| Shelf for draggable files | Inherited code, on | Test Explorer, browsers and missing files |
| Timer, tasks, calendar | Inherited code; calendar off | Add recurring reminders, snooze and persistence |
| Weather, clock and batteries | Partly inherited | Test network errors and peripheral batteries |
| Clipboard history with tabs and pins | To be implemented | Memory/disk limits and content rules |
| Sending files to the phone | 0.1.6: QR/LAN TLS preview with Android+iPhone companion and consent on the PC | Real testing, signed iPhone distribution, resources and network; Bluetooth later |
| PC Deck and phone remote control | To be implemented | Pairing and separate companion app |
| Alternative bar with Start, tray and apps | To be implemented | Dedicated module and reliable restoration |
| FPS, temperatures and in-game statistics | Only inherited CPU/RAM statistics | Data sources and tests with different games |
| Microphone mute and call timer | To be implemented | Windows audio integration |
| Independent widgets on the desktop | 0.1.4: optional GDI clock, off by default, GUI not tested | Check lifecycle, cost, DPI and visibility; then other widgets and positioning |
| AI agent status | Inherited reading of local Claude usage | Operating states of Codex and other agents |
| Notification history | Inherited previews | Test access, archive and limits |
| Twitch/YouTube chat and OBS status | To be implemented | Official APIs and authentication |
| Volume, brightness, Wi-Fi and other controls | Incomplete in the base | Native actions and alternatives per hardware |
| Panel with websites | To be implemented | Component loaded only on request |
| Themes and liquid glass | 0.1.5: four palettes and native icon bar; GUI not tested | Visual testing, coordinated desktop preset and optional glass with a GPU budget |
| Languages and accessibility | To be developed | Italian, keyboard, contrast and UI Automation |

The phases cover all the features above; the order keeps the cost of each one measurable.

Current priorities: [compact native navigation](MODERN-NAVIGATION.md), [local file exchange with Android and iPhone companions](PHONE-SHARE.md), then completing the [coordinated desktop](DESKTOP-EXPERIENCE.md). 0.1.6 brings pairing and files to the preview stage; testing on phones, Bluetooth and a full remote control remain separate increments.

## Phase 0 — base and measurements

Build the fork, run the tests, check the initial profile and record resource use. Criterion: reliable startup, expansion, closing and exit; data separate from Ada; no user setting overwritten.

## Phase 1 — everyday use

Music, volume, microphone, quick app launch, file shelf, clipboard and timer. An interface with direct access to favourite features, large controls and separate settings. Criterion: every command works with keyboard and mouse; disabling a module also stops its background activity, after any documented timeouts.

## Phase 2 — organisation and desktop

This phase becomes the priority after the opening/reliability base: coordinated preset, static wallpaper, desktop clock and widgets, then bar/dock. Glass and animated wallpaper will be options measured separately.

Recurring reminders, calendar, weather, notifications, widgets and multiple monitors. Criterion: tests at 100/125/150/200% DPI, sleep/resume, disconnected monitor, remote desktop and fullscreen behaviour.

## Phase 3 — phone and alternative bar

LAN sharing, remote control and taskbar. Criterion: explicit activation, recognisable connection and restoration of the Windows taskbar if the app ends.

## Phase 4 — integrations and advanced features

Gaming statistics, agents, OBS, chat, websites and themes. Each integration has its own budget and can stay off. Full compatibility with exclusive fullscreen and anti-cheat needs specific checks; it is not guaranteed.

## Architectural choices

Reuse integrations that already work before rewriting them. Profile the expensive paths. Move network and slow operations off the UI thread. Add an explicit start/stop lifecycle to every module, and bounded caches. Open a web component, if there is one, only on request and measure its processes separately; always offer a light configuration.
