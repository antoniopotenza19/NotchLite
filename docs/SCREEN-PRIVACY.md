# Taskbar and screen sharing

NotchLite has two separate settings:

- **Tray only** keeps the panel in tool-window mode, with no taskbar button and no Alt+Tab entry. The icon in the notification area lets you reopen the panel and exit.
- **Exclude from capture** asks Windows to leave NotchLite's own windows out of captures that respect this setting. The window stays visible on the local monitor.

The two options are independent. Hiding the taskbar button does not change what a screen share captures. Both are on when the corresponding preference is missing. You can change them in Settings or from the tray icon's menu. Values explicitly set to off are kept.

Reloading the settings stops a transcription in progress before the windows are changed or recreated; resuming it needs a new confirmation. This avoids listening on through the transition.

## Windows and accessibility

The main panel uses `WS_EX_TOOLWINDOW` when Tray only is on. A panel opened explicitly can still take focus and keyboard input: staying out of the taskbar does not require `WS_EX_NOACTIVATE`. The background capsule keeps its own no-activation mode. Dashboard, call assistant and clock are already separate tool windows.

Exclusion covers NotchLite's windows, through the public API `SetWindowDisplayAffinity` with `WDA_EXCLUDEFROMCAPTURE`. The API requires a top-level window that belongs to the calling process, and an active Desktop Window Manager. The full exclusion value is supported from Windows 10 version 2004, build 19041, onwards; on earlier versions Windows may show empty content instead.

## Status and limits

A positive result from the API means that Windows accepted the request, not that a particular video-conferencing app was tested. `GetWindowDisplayAffinity` can read the configuration back, but its documentation limits success to layered windows with DWM active. A missing read-back is not evidence that a capture succeeded or failed. The build reports system errors and does not claim universal protection.

If Windows refuses the requested setting, the main window stays hidden and the auxiliary windows involved are closed. The tray icon remains available: its tooltip reports the problem, and its menu lets you turn off **Exclude from capture** to use the panel again without exclusion. Once the settings are applied successfully, the panel can be shown again. Unsupported configurations are not presented as successful full exclusion.

The command `NotchLite.exe --privacy-check` only reads the Windows version and the DWM state. It does not create windows, does not apply the affinity to a real window and does not test a screen share; the output spells out these limits.

The tray icon and system menus may stay visible because they are not among the windows the app applies this exclusion to. This feature does not hide the process from the system and does not change the windows of Codex Desktop, browsers or other applications. Photographs of the monitor and capture paths that do not respect the API are outside NotchLite's control.

Before you share, check the preview in your call app in the mode you will actually use: full screen or single window. No windows were opened and no sharing was started during development; visual testing remains separate from code tests and compilation.

## Sources

- [Microsoft: SetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity).
- [Microsoft: GetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowdisplayaffinity).
- [Microsoft: extended window styles](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles).
