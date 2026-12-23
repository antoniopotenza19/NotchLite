# Monitors for the notch and the call panels

**Settings > Notch monitor** chooses the screen for the main notch. Each click moves to the next monitor, including the primary one. The value DISPLAY1, DISPLAY2 and so on identifies the Windows device. The choice is saved and applied at once, without a launcher that moves windows by fixed amounts. A profile with no preference uses the primary monitor. If the chosen screen is disconnected, the notch goes back to the primary for the time being and keeps the preference for when the screen returns.

The notch aligns to the top centre of the usable screen area, and also respects a taskbar placed at the top. The panel keeps its current graphics scale: this increment does not certify full handling of different DPI values across monitors. If the chosen area cannot contain the window, the notch temporarily uses the primary monitor and keeps the preference; it does not start in a clipped position.

**Assistant monitor** separately chooses the secondary monitor for the chat and call panels. When the notch is on the same monitor, the panels leave free the top strip that holds the whole open notch, plus a margin. Text therefore does not end up behind the notch, and the panel does not jump when the capsule opens or closes. On small screens the panels may stay unavailable rather than overlap the controls or move to the primary monitor.

Moving the panels or reloading the settings stops a transcription in progress; resuming it needs a new confirmation. The tray and capture settings are described in [SCREEN-PRIVACY.md](SCREEN-PRIVACY.md).
