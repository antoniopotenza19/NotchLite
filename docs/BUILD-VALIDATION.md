# Checks on the first portable build

Historical document about the build before the review. For the corrected build, compiled and checked with 15 tests, see [VALIDATION.json](review/VALIDATION.json) and [the summary](review/SUMMARY.md). The resource figures here were not measured again after the fixes.

Date: 23 November 2026. Sources of the local NotchLite fork, derived from Ada at the revision given in PROVENANCE.json.

## Compilation and tests

- Rust 1.100.0, commit 0ef1bc386059596dada8fb65b50425aab2ea637a.
- Cargo 1.100.0; target x86_64-pc-windows-gnu.
- Standalone components rustc, cargo, rust-std and rust-mingw from the official servers static.rust-lang.org. SHA-256 of the packages compared with the official manifest.
- Toolchain and cache in the project's work folder; no system installer was run.
- cargo test --locked: 10 tests passed, 0 failed. They cover the initial profile and preservation of settings, URL shortcuts, and the parser and logic of the football module.
- cargo build --release --locked: succeeded. Five warnings for inherited unused code; no errors.
- notchlite.exe: 756736 bytes.
- SHA-256: FEA7E68C35874112C509282887DC90EA8417EA568A9DE8216BC6ACE40BD1B5E7.

## Startup

Started from the portable package with the session's ordinary PATH, without adding the compiler. The process was active and responding; the window title NotchLite and the main handle were present. Test profile isolated under work/app-smoke: correct initial settings, without changing the user's real ones.

The native interface control did not return a selectable window for this overlay. Hover expansion, navigation, drag-and-drop and graphic rendering were therefore not checked visually. The test process was closed after the measurements.

## First resource sample

15 seconds of settling, then 60 samples over 60.596 seconds. Initial profile: file shelf, tasks and focus; other modules disabled. Windows 10.0.26300.0, 8 logical processors.

- Private memory, average/maximum sampled: 36.938 MiB.
- Working set, average/maximum sampled: 48.777 MiB.
- No increase of the CPU counter observed in the sample. The rounded result is 0%, within the counter's resolution: it does not show that usage is always nil.
- Sampled maxima: 14 threads, 1050 handles.
- A separate reading of the process's TCP connections returned zero connections. It is not a complete traffic capture.

The summarised public sample is in benchmarks/base-idle.json, without process identifiers. Raw CSV and JSON stay in the local evidence and are not published.

These measurements cover only the idle process during this test. They do not include GPU memory, external processes, load with music, interactive use or all modules active. A single interval does not rule out resource leaks in the long term.
