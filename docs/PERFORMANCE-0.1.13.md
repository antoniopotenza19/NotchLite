# NotchLite 0.1.13 resources and metadata

27 November 2026. GNU binary installed, SHA-256 `894ad31219db0fcf20dec7654b12b18036e2c1a87f39ee749fa342843aa1f6b8`. Preferences kept.

Sample of 22.926 seconds, UI only with notch and call reader visible, listening off: maximum working set **77.47 MiB**, maximum private commit **90.90 MiB**, average CPU normalised over 8 logical processors **0.23%**. Up to 21 threads and 1357 handles observed. The code adds no workers or timers; DWM and system libraries may create resources of their own. This is not a controlled comparison with 0.1.12.

The measurement excludes Whisper, the Codex server, GPU memory and the DWM compositor. Active transcription costs extra: [earlier benchmark](review/iteration-13/TRANSCRIPTION.md), profile unchanged. The current file-only check again confirmed the GPU on a public six-second WAV in 5262 ms: a single test, not a live benchmark or a latency limit. The time varies with cache and load.

Metadata-only reading of the owned windows: two cards visible, configuration controls hidden, Stop and toggle present, listening off, no intersection with the notch. DWM backdrop read as 3 (transient), HRESULT 0. This confirms that the request was accepted; it is not visual evidence of blur, text or keyboard. No desktop, input or screenshot was used.

The audio check read one active render session and zero Teams sessions at that moment: it is not a test of the reported call. No capture or microphone. [Validation and limits](review/iteration-14/VALIDATION.json).
