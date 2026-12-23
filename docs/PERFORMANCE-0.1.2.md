# RAM and CPU — NotchLite 0.1.2

Measured on 23 November 2026 on the session's PC, release build Rust 1.100.0 x64 GNU. Two separate starts, 15 seconds of settling and 60 samples about one second apart for each scenario. Observed duration about 60.6 seconds each.

| Scenario | Average working set MiB | Peak sampled MiB | Average private memory MiB | Private peak MiB | Average CPU, % of whole PC |
|---|---:|---:|---:|---:|---:|
| Capsule / background, idle | 43.6 | 43.7 | 45.4 | 45.4 | 0.0000 |
| Panel open, idle | 42.8 | 46.4 | 40.3 | 45.7 | 0.0258 |

Profile checked after the sample: Shelf, Todo, Focus and Settings; mascot off. Music, network/weather, system monitor and notifications disabled. No files added and no timer started. In the background case, visibility follows the fullscreen policy; the state of the desktop or other apps was not forced.

The working set is the process's resident RAM, including shared pages. Private memory is a different view of the memory committed by the process: it must not be added to the working set. The peaks are sampled maxima, not a guarantee of the maximum between samples.

0% CPU in the background means that the counter recorded no increase in this interval and at its resolution, not that consumption is nil forever. The measurement does not include GPU memory, DWM, other processes, the compiler or Codex. It is not a benchmark with all features active, nor a test of interactive or long-term use.

The initial budget of 40 MiB of private memory is not yet met in all scenarios. The two starts have different distributions of cache and resident pages; it cannot be concluded that opening the panel structurally reduces memory. The historical 0.1.1 sample is not a controlled before/after comparison.

Summarised raw sources: [background](benchmarks/v0.1.2-background.json), [panel](benchmarks/v0.1.2-panel-open.json). CSV and process identifiers stay in the local evidence.

## The full look of Windows

The measurement concerns the current notch. Bar/dock, coordinated wallpaper, desktop clock and widgets are not implemented yet. [DESKTOP-EXPERIENCE.md](DESKTOP-EXPERIENCE.md) now defines the overall visual priority, with Light and Glass profiles and separate budgets. These future components cannot be attributed to the numbers measured here.
