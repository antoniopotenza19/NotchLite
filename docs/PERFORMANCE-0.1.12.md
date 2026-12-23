# NotchLite 0.1.12 resources — 27 November 2026

GNU binary SHA-256 `57302cea862737f4d900390c3781dfd604a12d28741e711654bd851a0b495ebf`, installed and started from the CLI, without screenshots or desktop input. Preferences kept. OS metadata: notch on the secondary monitor and one call panel visible, no intersection. This is not a visual check of text or interaction.

Idle sample of 20.199 seconds after startup: maximum working set **61.75 MiB**, maximum private commit **51.87 MiB**. Sampled CPU **0.0%**, below the counter's resolution in the interval, not a promise of zero consumption. 8 logical processors, up to 20 threads and 1116 handles. Listening and Whisper are not active. Excludes the Codex server and GPU memory. A short sample, different from the historical profiles: it does not show a general regression or improvement in memory.

During Turbo inference the separate cost is higher: [CPU/GPU samples and accuracy](review/iteration-13/TRANSCRIPTION.md). The Whisper process ends after each segment; the model does not stay resident when listening is off. The whole app was not measured during a real call.

[Tests, hashes and limits](review/iteration-13/VALIDATION.json).
