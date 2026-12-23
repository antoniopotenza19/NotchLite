# Teams: the panel is visible but there is no transcription

The panel can appear using metadata alone. That does not show that capture was confirmed or that audio is arriving. Version 0.1.13 separates these steps and makes errors readable even without opening the dashboard.

1. Open **Controlli** (Controls) in the call panel and select the active Teams source.
2. Choose **Trascrivi** (Transcribe) or **Trascrivi + AI** (Transcribe + AI). Confirmation remains explicit.
3. The panel goes back to **Lettura** (Reading). The ASCOLTO (listening) indicator and Stop stay visible.
4. If there is no text, read the message in the transcription card and open Controlli for received audio, samples above threshold, segments and results.

| Message or value | Meaning |
| --- | --- |
| Ascolto spento (listening off) | Detection did not start a recording |
| Nessun audio ricevuto (no audio received) after 12 s | No packets arrive from the selected process |
| Audio silenzioso (silent audio) after 12 s | Silent packets arrive; it may be a pause |
| Audio ricevuto, ma sotto soglia (received, but below threshold) | The RMS gate has not yet detected loud enough samples |
| Segments > 0, results still missing | The local engine is processing; errors and timeouts are reported |
| Empty results | The engine returned empty text; check source and language |
| Sessione non disponibile (session unavailable) | Owner or identity changed: choose again and confirm |

Teams detection now includes active sessions even if the app was enabled after the call began or a Windows ducking event is missing. A WebView2 session is linked to Teams only through verified, bounded ancestors. It is a hint for asking consent, not proof of a call. Not every `msedgewebview2.exe` is treated as Teams.

The session's current owner is rechecked through `GetProcessId`. A PID change, a terminated process or an ambiguous session invalidates the old target. The new owner needs a new confirmation. NotchLite never moves implicitly to a sibling process, to the Teams root or to the PC's global audio.

The CLI diagnostic `notchlite.exe --call-audio-check` observes only metadata for about 2.2 s and returns counts. It does not open a microphone or capture, does not start Whisper or windows, and does not print PIDs, names or session identifiers.

**Limit:** the cause of the Teams call reported by the user has not been reproduced. The fixes address defects that can be verified in the code, plus diagnostics; no new call was listened to. Process loopback is independent of the physical output, so changing headphones is not a proven solution. The next test during a call must check the real path.

Sources: [Microsoft process loopback sample](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/), [GetProcessId and stream switching](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessioncontrol2-getprocessid).
