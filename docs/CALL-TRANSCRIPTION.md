# Local call transcription

The `call_stt` module uses **local whisper.cpp, on CPU or explicit Vulkan** to turn short audio segments into text on the PC. It does not open microphones, WASAPI sessions, browsers or network clients. Capturing the chosen source (an app or an explicit audio output) and sending the text to Codex are separate responsibilities of the call controller.

## Preparation

From PowerShell, in the project folder or the portable package folder:

```powershell
.\tools\Setup-CallTranscription.ps1
# Smaller profile, with the same voice detector:
.\tools\Setup-CallTranscription.ps1 -Model tiny
# Explicit choices: model, backend and threads of the ASR process.
.\tools\Setup-CallTranscription.ps1 -Model small -Backend cpu -Threads 4
# GPU candidate to validate on your own hardware, without starting to listen:
.\tools\Setup-CallTranscription.ps1 -Model turbo -Backend vulkan -Device 0 -Threads 4
```

The setup offers **Small Q5_1 + Silero VAD on CPU, four threads**, with Italian set explicitly. Tiny, Base and Large v3 Turbo remain selectable. Small and Turbo download about 190 MB and 574 MB of weights respectively: size on disk is not a measure of RAM during inference. `-Threads` accepts one to eight; `-Device` chooses a GPU index and is used only with Vulkan. There is no automatic selection based on the card's name or WMI values. `-Language en` or `-Language auto` are available if the call uses another language. The setup updates `runtime.json` only in the NotchLite folder. A session already confirmed keeps its initial configuration: using the updated profile takes Stop and a new confirmation. It does not restart on its own.

The script downloads pinned dependencies and verifies SHA-256 **before** extracting or using the files. It prepares `%LOCALAPPDATA%\NotchLite\whisper\runtime.json`; it does not change the global PATH, starting with Windows or audio settings. The setup does not start listening or an inference. It requires Windows x64 and a local folder with no junctions or other reparse points in the path components.

With `-Backend cpu` the runtime is the official [whisper.cpp v1.9.2](https://github.com/ggml-org/whisper.cpp/releases/tag/v1.9.2), asset `whisper-bin-x64.zip`, about 8.2 MB compressed. With `-Backend vulkan` the setup prepares the package [Subtitle Edit whispercpp-195](https://github.com/SubtitleEdit/support-files/releases/tag/whispercpp-195), asset `whisper-vulkan-x64.zip`, about 13 MB compressed: it is a third-party build of the whisper.cpp project, whose CLI reports **1.9.5-dev**. It is not a binary published by ggml-org. The setup runs neither runtime.

The CLI and DLLs of each backend are extracted with a separate whitelist into a new folder. CPU and Vulkan libraries, or libraries from earlier installations, are not mixed. The multilingual models come from the [original repository of the converted models](https://huggingface.co/ggerganov/whisper.cpp/tree/5359861c739e955e79d9a303bcbc70fb988958b1). Small Q5_1 takes 190,085,487 bytes; Turbo Q5_0 574,041,195 bytes; Base Q5_1 59,707,625 bytes and Tiny Q5_1 32,152,673 bytes. The voice detector `ggml-silero-v6.2.0.bin`, 885,098 bytes, comes from the [project's VAD repository](https://huggingface.co/ggml-org/whisper-vad/tree/9ffd54a1e1ee413ddf265af9913beaf518d1639b). The separate MIT texts of whisper.cpp, the Whisper model and Silero are kept next to the runtime. These optional components remain separate processes and files, without linking the Whisper library into the notch process.

| File | SHA-256 |
| --- | --- |
| `whisper-bin-x64.zip` | `49dcc16de826f20bd53d44f947a1ae49dfa81f86cad67a64d80820cb192d674a` |
| `whisper-vulkan-x64.zip` (`whispercpp-195`) | `89f2c36455939ad42e08b2107bd6b47105b6d9c1a2b0916cbb500ec27deb520a` |
| `ggml-base-q5_1.bin` | `422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898` |
| `ggml-tiny-q5_1.bin` | `818710568da3ca15689e31a743197b520007872ff9576237bda97bd1b469c3d7` |
| `ggml-small-q5_1.bin` | `ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb` |
| `ggml-large-v3-turbo-q5_0.bin` | `394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2` |
| `ggml-silero-v6.2.0.bin` | `2aa269b785eeb53a82983a20501ddf7c1d9c48e33ab63a41391ac6c9f7fb6987` |
| `whisper-cli.exe` CPU 1.9.2 | `95e3c0b0e778ad9499eb0125f97c1dcf437dd9eb4ea77050b043574f93c2631d` |
| `whisper-cli.exe` Vulkan `whispercpp-195` | `1ef8f16edf2f8df429e7e1d18c9af073f66d594813e9aae739e5bdf015a61985` |

Tiny/Base use the pin `c521a4b02f422512d734391fdf08bb08c0862f68`; Small/Turbo use `5359861c739e955e79d9a303bcbc70fb988958b1`. A new preparation creates a separate runtime directory; old files are not deleted implicitly.

The manifest stores `backend` (`cpu` or `vulkan`), `device` and `threads`, in addition to the earlier fields. Earlier manifests remain compatible: without these fields, CPU and two threads are kept. Using the new profile takes Stop and a new confirmation; the setup does not change a session in progress. Runtimes and models are not included in the executable or the portable package.

### Vulkan provenance and limits

The Subtitle Edit build is traced to the [pinned public workflow](https://github.com/SubtitleEdit/support-files/blob/358047ebca4410be9636974795e68e01427b6f53/.github/workflows/build-whispercpp-release.yml) and its [successful run](https://github.com/SubtitleEdit/support-files/actions/runs/38219803908). The workflow compiles from an upstream ref supplied at launch, with Vulkan on, SDL2 off and shared libraries. The upstream tag v1.9.5 resolves to commit `d1be6fde11ac6e0407606b4e42fe72d34add8037`. This link and the package pin are not an independent reproduction of the build or a cryptographic source-to-binary attestation.

The Vulkan profile requires an explicit `--no-flash-attn`. Upstream documents [crashes with Flash Attention on RX 9070 XT](https://github.com/ggml-org/whisper.cpp/issues/3806); version 1.9.5 also includes fixes for [writes beyond the shared memory limit](https://github.com/ggml-org/whisper.cpp/commit/cdc873029c1f4e58356914b7ab791d295897f5b5) and [reuse of temporary buffers](https://github.com/ggml-org/whisper.cpp/commit/82fa9df72991472c5a775e21944887122f2c39d1). These sources justify the cautious choice; they do not show the cause of the intermittent crash observed in the 1.9.2 candidate, nor guarantee stability on the user's PC. Validating the 1.9.5 candidate remains separate from preparing the files.

A card with a compatible Vulkan driver can run this runtime without installing an SDK. The setup installs no SDK or drivers. "Vulkan requested" indicates a configuration: you have to check that inference really uses the chosen GPU. The index can change with hardware, drivers or environment overrides; do not assume that GPU 0 always identifies the dedicated card. The GPU can change latency and consumption; accuracy also depends on the model and the audio and must be measured on the same samples.

In 0.1.12 the worker removes the overrides `GGML_VK_*`, `GGML_VULKAN_*` and `WHISPER_ARG_*` from the child process's environment only, then sets device and no-flash explicitly. It reads only the limited initial metadata of the runtime: model allocation on the device, selected backend and compute buffer. It does not save stderr or recognised text in the logs. The later CPU VAD does not invalidate this confirmation. If the confirmation is missing and there is text, the inference fails: no CPU result is presented as GPU. Silence and absence of voice can legitimately return empty text without GPU confirmation. The diagnostic `--call-transcription-check` exposes `profile` and `gpuVerified`.

The [Italian comparison of 0.1.12](review/iteration-13/TRANSCRIPTION.md) verified this profile on the RX 9070 XT; it does not certify other GPUs, drivers or the quality of a real call. In the panel, the profile comes from the session's frozen configuration, without re-reading files while drawing.

## Operation and limits

`SttWorker::new` checks the configuration and stays inert: no threads and no model loaded. The first segment starts a worker; each segment is processed by a single hidden CLI process, which ends before the next one. The model is therefore released between inferences. The initial configuration uses Italian, four threads in the new CPU setup, beam search with five candidates and the full audio context (`audio-ctx 0`), with PCM16 mono 16 kHz segments at most eight seconds long. The forced greedy profile with a single candidate and no fallback was removed. The Silero detector accepts voice from 100 ms and adds an audio margin of 160 ms, so that short replies are kept too. The earlier runtime without `vadModel` remains usable, with a message that suggests updating the setup.

Digital silence does not start the model. After a cut at six seconds, the retained overlap does not count as new voice: a pause is no longer sent as a second segment containing only overlap or zeros. No blacklists of recognised words or sentences are applied.

There is room for only one waiting segment besides the one being processed. A new segment can replace the queued one; `ReplacedQueued` lets the controller show a gap explicitly. The result also has a single slot: `dropped_results` reports unread results that were replaced. The text of each result is limited to 8 KiB. An inference longer than 30 seconds terminates the owned process and returns an error.

The capture generation and the segment identity are passed to the result unchanged. The controller uses the identity to tell audio overlap from words the speaker really repeated; a separate epoch handles cancellation and late results. `stop` is terminal: it revokes the epoch, empties the queues, interrupts only the owned Whisper process and wakes the worker. The UI waits at most about 500 ms; a system call may finish later and keeps its own references.

To talk to the CLI, the segment is written to a unique TEMP directory with an ACL reserved to owner and SYSTEM. Temporary WAV and text are deleted by the RAII owner at the end, even on error or Stop. A sudden stop of the process or system may leave residue: physical deletion of the disk blocks is not promised. The worker does not write the transcript to the logs and does not keep a recording of the call.

## Repeatable check

The module exposes `check_file(path, language)` for an explicit headless test on a PCM16 mono 16 kHz WAV of at most eight seconds, with an absolute local path. Runtime, model, fixture and TEMP directory refuse network drives and reparse points. The parser checks header, format, lengths and sizes before inference. This function activates no audio device or network; the app's CLI integration is recorded separately by the coordinator.

On 26 November 2026 the real CLI was run on the first six seconds of the [public WAV supplied by whisper.cpp](https://github.com/ggml-org/whisper.cpp/blob/v1.9.2/samples/jfk.wav), without playback, microphone, GUI or call capture. The opening English sentence was recognised. This is a limited functional check, not a WER test or evidence of accuracy on Italian, accents, noise or several speakers. The following table describes that **historical Tiny/context 512 profile**, not the new Base/VAD profile.

| Measurement of the Whisper process alone | Result of a single inference |
| --- | --- |
| Windows / CPU threads | build 26300 / 2 |
| Model / audio context | tiny Q5_1 / 512 |
| Audio length / elapsed time | 6 s / 0.309 s |
| Peak working set sampled | 96.12 MiB |
| Peak committed private memory sampled | 605.76 MiB |
| CPU time sampled | 0.391 s |

Sampling every 20 ms, nine samples. Working set and committed private memory are different measures: the second value is not an equivalent physical RAM usage. UI, capture, Codex server and GPU are excluded. These values do not show the consumption or latency of the whole pipeline. The earlier full audio context had taken 0.675 s on the same sample; the 512 profile was chosen for short segments.

## Quality fix of 27 November

To investigate transcription errors on Discord, three synthetic Italian WAVs were generated with Microsoft Elsa Desktop, without audio playback or capture. On the same reference text, 17 words after normalising case and punctuation, the old Tiny/greedy/512 produced eight word edits; Base/beam/full context with VAD produced two. This is a comparison on three TTS sentences, not a measure of accuracy on a real call or a WER representative of Italian.

In direct tests, silence and a synthetic click produced no text with the new VAD. Two further synthetic samples, "sì" (yes) and "no", were recognised with the voice threshold of 100 ms. No Discord audio was listened to or saved during these checks. Noise, compression, accents and the actual volume of the user's call remain to be tested.

Base needs more memory than Tiny: the working set in the historical table must not be attributed to the new profile. The model is still loaded only during inference of the segment and released when the process ends.

Small and Turbo now have a [separate comparison on public Italian](review/iteration-13/TRANSCRIPTION.md). The historical values of the idle notch describe the UI with that profile's modules: they do not include the Whisper process, the VRAM used by Vulkan or the shared Codex server.

An independent Rust harness that includes the same `src/call_stt.rs` passed six tests: language/path, cancellation, result replacement, WAV and TEMP cleanup, parsing of the diagnostic file and refusal of relative/UNC paths. The real Rust worker then recognised the public fixture in 762 ms in the last run, without capture, GUI or network. This test does not replace compiling the whole app or testing the call pipeline.

Tests of the controller, the WASAPI capture and the GUI are reported separately in the iteration's validation records.

## Sources

- [CLI and options of the pinned version](https://github.com/ggml-org/whisper.cpp/blob/v1.9.2/examples/cli/cli.cpp).
- [whisper.cpp license](https://github.com/ggml-org/whisper.cpp/blob/v1.9.2/LICENSE).
- [Card and MIT license of the converted models](https://huggingface.co/ggerganov/whisper.cpp/blob/c521a4b02f422512d734391fdf08bb08c0862f68/README.md).
- [Original Whisper license](https://github.com/openai/whisper/blob/main/LICENSE).
- [VAD supported by the CLI of the pinned version](https://github.com/ggml-org/whisper.cpp/blob/v1.9.2/models/download-vad-model.sh).
- [Silero VAD license](https://github.com/snakers4/silero-vad/blob/446da2ad95fc90d67a3b12e12ea3f5410b9b3ec4/LICENSE).
