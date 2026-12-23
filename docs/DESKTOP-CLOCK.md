# Independent clock — preview 0.1.4

This module is the first element separate from the notch, on the way to a coordinated desktop. It is off by default: neither having the code nor updating the preview turns it on.

## Intended behaviour

Settings > **Desktop clock** saves the activation. The widget shows the time in 24-hour format and the local date, with the notch's preset, including Rose since 0.1.5. Changing preset reuses the existing window. The same switch turns it off.

The first version uses a fixed position in the primary monitor's work area, at the top centre below the notch. Dragging and custom positions are not there yet.

It is visible only while the desktop is active: the window is shown when the foreground window has class Progman or WorkerW, and hidden when another application is active. This policy is deliberately limited: it is not the same as a widget anchored behind the desktop icons, and it does not guarantee visibility in uncovered parts of the desktop while an app is active. Shell recognition, Win+D, Peek, virtual desktops, focus and monitor changes still need real tests.

The window is not topmost, does not ask for activation and lets clicks through. It does not change the wallpaper, taskbar or Explorer windows, and installs no hooks. The [Microsoft documentation on layered windows](https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features#layered-windows) describes click-through with WS_EX_TRANSPARENT; this module's actual behaviour remains to be tested.

The visibility check uses the existing tick, so it may follow a foreground change about one second late. If the module fails to start or update, the notch reports that it is unavailable; to retry, turn Desktop clock off and on again in Settings.

## Cost and lifecycle

The module uses GDI on the existing UI thread. It does not create a second Direct3D device, web engine, thread or timer. It uses the existing tick and updates its content when minute, date, visibility, scale or preset change. With the module off, neither the window nor its fonts are created.

Its message procedure is separate from the notch's; closing only the widget must not end the app. A general exit also closes the window and releases its resources. A widget error is reported in the notch without blocking its use.

These are properties of the code, not a measurement of RAM or GPU. The extra cost of the clock when on must be measured in a later session where the GUI is allowed.

## Checks and limits

At the user's request, this iteration uses only code, synthetic tests and command-line compilation. The app and the widget are not started; no desktop is used or changed.

The CLI tests cover the off flag and explicit activation, preservation of the other preferences, time formatting, change of day and calculation of the window bounds. Rendering, actual resources after repeated openings, DPI, fullscreen and behaviour above the icons remain to be checked.

Coordinated wallpaper, dock, glass and other widgets stay in the [desktop roadmap](https://github.com/antoniopotenza19/NotchLite/blob/main/docs/DESKTOP-EXPERIENCE.md).

Results of this iteration: [34 tests and build](https://github.com/antoniopotenza19/NotchLite/blob/main/docs/review/iteration-4/VALIDATION.json), [independent review](https://github.com/antoniopotenza19/NotchLite/blob/main/docs/review/iteration-4/REVIEW.md). The deferred-close test uses an empty manager and creates no windows or fonts.
