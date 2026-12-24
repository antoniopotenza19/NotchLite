# Movable panel and sharing — preview 0.1.19

NotchLite distinguishes two settings:

- **Tray only** keeps the panel in tool-window mode, without a taskbar button and without an Alt+Tab entry. The icon in the notification area lets you reopen the panel and exit.
- **Exclude from capture** asks Windows to leave NotchLite's own windows out of the captures that respect this setting. The window stays visible on the local monitor.

The two options are independent. Hiding the taskbar button does not change what is captured during sharing. Both are on when the respective preference is missing. You can change them in Settings or from the tray icon's menu. Values explicitly turned off are kept.

Reloading the settings stops a transcription in progress before changing or recreating the windows: resuming it needs a new confirmation. This avoids continuing to listen during the transition.

## Sharing a single window

The transcription box is a **separate** top-level window of NotchLite, not an element inserted inside Teams, the browser, the editor or another window you choose to share. Keep **Exclude from capture** on: the app requests `WDA_EXCLUDEFROMCAPTURE` before its panels are shown. On the verified local profile Graphite and exclusion are on; the preference on other PCs should be checked in the settings.

Dragging in 0.1.19 uses the same window/HWND; it does not recreate it and does not remove the affinity request. DWM glass and the font are not a protection from captures. The request also holds if the panel is moved over the rectangle of another app on the local monitor; it is not evidence of how the sharing client behaves.

Before a call check the preview of the **single window** chosen in the client you will use. If the client instead shares the monitor, an area or its own composite capture, the perimeter is different. Windows limits the protection to the capture paths that respect this API: it is not possible to guarantee that the panel is absent from every piece of software or mode. 0.1.19 has no real Teams/Discord sharing test and no screenshots.

## Windows and accessibility

The main panel uses `WS_EX_TOOLWINDOW` when Tray only is on. A panel opened explicitly keeps the ability to receive focus and keyboard input: being absent from the bar does not require `WS_EX_NOACTIVATE`. The background capsule instead keeps its own mode without activation. Dashboard, call assistant and clock are separate tool windows. The call panel keeps `WS_EX_TOOLWINDOW` and the same identity while moving; the gesture neither starts nor stops audio.

The exclusion concerns NotchLite's windows, through the public API `SetWindowDisplayAffinity` with `WDA_EXCLUDEFROMCAPTURE`. This API needs a top-level window belonging to the calling process and an active Desktop Window Manager. The full exclusion value is supported from Windows 10 version 2004, build 19041, and later versions; on earlier ones Windows can apply the empty-content behaviour.

## Status and limits

A positive result from the API indicates that Windows accepted the request, not that a particular video conferencing application has been tried. `GetWindowDisplayAffinity` can read the configuration back, but its documentation limits success to layered windows with DWM active. The absence of a read-back is not evidence of a successful or failed capture. The build reports system errors without declaring universal protection.

If Windows refuses the requested setting, the main window stays hidden and the auxiliary windows involved are closed. The tray icon stays available: the tooltip reports the problem and its menu lets you turn off **Exclude from capture** to use the panel again without exclusion. A new successful application of the settings allows it to be shown again. Unsupported configurations are not presented as a successful full exclusion.

The command `NotchLite.exe --privacy-check` only reads the Windows version and the DWM state. It does not create windows, does not apply the affinity to a real window and does not test screen sharing; the output states these limits.

The tray icon and the system menus can stay visible because they are not among the windows to which the app applies this exclusion. This function does not hide the process from the system and does not change the windows of Codex Desktop, browsers or other applications. Photographs of the monitor and capture paths that do not respect the API are not controlled by NotchLite.

Check the preview in the actual mode you will use: full screen or single window. During development no windows were opened and no sharing was started; visual testing remains distinct from code tests and compilation.

The metadata diagnostic run by the coordinator on 0.1.19 detected Windows build 26300 and DWM active, with OS support for exclusion. It did not create windows, apply affinity to a real window or start sharing: it is not a test of the panel's invisibility.

The check of the new position and style is documented in the [0.1.19 record](loops/glass20/STATUS.md): code tests are not evidence that a video conferencing client respected the affinity.

## Sources

- [Microsoft: SetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity).
- [Microsoft: GetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowdisplayaffinity).
- [Microsoft: extended window styles](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles).
