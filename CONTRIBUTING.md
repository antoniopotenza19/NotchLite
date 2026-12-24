# Contributing to NotchLite

NotchLite is an experimental fork of Ada. Keep attributions and licenses in your contributions.

Before changing a function, read its callers and find a concrete case. Prefer the smallest fix, with a test that would fail if the defect came back. Do not add libraries for something Rust or the Windows APIs already provide.

Run `cargo test --locked` and `cargo build --release --locked`. For UI changes, try startup and exit, keyboard, hover and the DPI settings involved. Separate tests you ran from static checks, and limit performance claims to the samples you actually took.

Known limits are collected in docs/review/quality.md, docs/review/security/REPORT.md and docs/ROADMAP.md.
