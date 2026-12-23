# Resources and tests

0.1.11 has a new [idle UI sample](PERFORMANCE-0.1.11.md): twenty seconds with the notch and a wide call panel, without starting transcription. The following measurements of earlier versions remain historical and are not controlled comparisons.

The 0.1.10 GUI and the clock were neither started nor measured: the connection to the Codex daemon was tested in headless mode. The daemon is a separate process and adds a RAM cost of its own; it is not included in the notch's historical measurements. The latest of those are the ones for 0.1.2 in [PERFORMANCE-0.1.2.md](PERFORMANCE-0.1.2.md): two idle scenarios, 60 samples each, base profile. The average working set was 43.6 MiB in the background and 42.8 MiB with the panel open. The budget of 40 MiB of private memory was not met in all scenarios. Do not attribute these values to 0.1.10, to the clock when on, or to the phone backend.

The values in the following table are initial budgets, not measured results. The first build's sample in benchmarks/base-idle.json and BUILD-VALIDATION.md remains historical.

| Metric | Target for the base profile |
|---|---|
| Private memory of the process, settled | try to stay within 40 MiB |
| Average CPU, idle notch | below 0.1% of the PC's total capacity |
| Visual response to a command | response begins within 100 ms |
| Resources after repeated use | no unexplained persistent growth |

Do not add up or confuse private memory, working set, EXE size and GPU memory. Report every value available. The base budget does not automatically apply to all modules enabled, to an embedded browser or to media decoding.

## Repeatable protocol

1. Release build with the lockfile; note revision, Windows, CPU/GPU, drivers, DPI, monitors and active modules.
2. First and second start: check that preferences are preserved.
3. Notch closed and no activity: 15 seconds of settling, 60 seconds of sampling.
4. Repeat with music playing, then with the panel open; report the results separately.
5. Open and close 100 times, drag files and change track. Repeat the sampling after resources are released.
6. Enable one module at a time, then disable it. Check that workers, timers, files and sockets stop within documented times.
7. Repeat after suspend and resume, and with another DPI scale.

The script Measure-Notch.ps1 records current private bytes and working set; the maxima in the JSON are maxima sampled in the interval. CPU is the difference in the process's CPU time divided by real time and logical processors. It is not electrical consumption. The JSON gives both the normalised percentage and the equivalent on one core.

For latency, use ETW traces or a recording with timestamps: checking the EXE file or timing Start-Process does not measure the first visible frame. For GPU and additional processes, use suitable Windows tools and a separate report.

## Checks not done yet

Accessibility, DPI/multi-monitor, network use of the optional modules, real fullscreen, prolonged use, GPU memory, clock and latency. The current CLI results are in the [validation report](review/iteration-10/VALIDATION.json). Opening and navigation had been observed in 0.1.2; the 0.1.8 GUI was not started. Process startup and idle consumption are checks separate from the full working of the interface.

## Optional transcription engine

On a public English WAV of six seconds, the separate whisper-cli CPU process with tiny-q5_1, two threads and audio context 512 took 309 ms. Sampled peaks: **96.12 MiB working set** and **605.76 MiB committed private memory**. The product's diagnostic took 281 ms. These measurements concern one file and Whisper alone: not the GUI, WASAPI, an Italian call or total latency. The engine starts for each segment and is not loaded when transcription is off. The base profile's budget does not apply to active transcription. See [CALL-TRANSCRIPTION.md](CALL-TRANSCRIPTION.md).

The tray/capture settings of 0.1.9 have pure tests and OS diagnostics; their cost in the GUI was not measured. [Current validation](review/iteration-10/VALIDATION.json).

## Call profile 0.1.10

Base Q5_1 and Silero VAD favour quality over the old Tiny with a reduced context. The cost of the engine started for each segment and of the Codex daemon is separate from the notch's base profile. The earlier Whisper measurements remain historical and do not describe this profile. There is no new measurement of the GUI during a real call. [Current checks](review/iteration-11/VALIDATION.json).

## Transcription 0.1.12

[Italian comparison and separate resources](review/iteration-13/TRANSCRIPTION.md): Turbo Q5_0 Vulkan 195, no flash, 6/159 edits against 39/159 for Base; warm median 1.134 s per process. Sampled peaks for 195: 129.95 MiB working set, 1726.13 MiB private commit. First, preliminary initialisation: 199.90/1790.36 MiB. Separate PDH test: 1181.39 MiB dedicated GPU memory and 1.5 MiB shared. These values cannot be added up and are neither the RAM of the whole app nor a maximum budget. The GUI was not measured during a call. The model is released between segments.

[Idle UI sample 0.1.12](PERFORMANCE-0.1.12.md): maximum 61.75 MiB working set and 51.87 MiB private commit over 20.2 s, notch and call panel visible, listening off. Does not include Whisper, Codex or GPU.

## Call reader 0.1.13

[Dedicated measurement](PERFORMANCE-0.1.13.md): UI with reader and requested DWM frame, listening off; maximum 77.47 MiB working set and 90.90 MiB private commit, average CPU 0.23% over 22.9 s. Excludes Whisper/Codex/GPU/DWM. No controlled comparison or real Teams test.
