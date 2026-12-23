# UI measurement 0.1.11

Sample of 20 seconds after five seconds of settling, GNU release build. Graphite, notch visible on the secondary monitor and wide call panel, 640×900 DIP. The app had just been restarted without starting transcription; the state "Ascolto spento" (listening off) was read at the final check.

| Metric | Value |
| --- | --- |
| Average working set | 45.92 MiB |
| Maximum working set sampled | 45.92 MiB |
| Average private memory | 40.52 MiB |
| Maximum private memory sampled | 40.52 MiB |
| Average CPU normalised to the PC | 0.0289% |
| CPU equivalent on one core | 0.2316% |
| Maximum threads sampled | 20 |
| Maximum handles sampled | 1122 |

Short measurement of a single process. It does not include GPU memory, DWM, the Codex daemon, the Whisper engine or a real call. It is not a controlled comparison with 0.1.10, nor evidence that memory does not grow after many drags. This measurement, with the call panel enabled, does not meet the base budget of 40 MiB private. The 0.1.2 measurements remain historical.

Script: `tools/Measure-Notch.ps1`, `Seconds=20`, `WarmupSeconds=5`. Raw output kept locally; summary and fingerprint in the [record](review/iteration-12/VALIDATION.json). No screenshot or desktop input was sent for the measurement.
