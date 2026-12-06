# NL34 finite loop benchmark

Run from the repository with Python 3.11+; no Python dependencies. This is a finite developer tool, not a background service. It never records an endpoint or microphone, opens the app, installs a model, or adopts a candidate automatically.

```powershell
# Default: validate every fixture hash/format and write a new report; no process or AI.
python tools/loop_bench.py --output C:/Temp/notch-validation
# Installed Whisper profile, baseline versus optional session glossary, no AI.
python tools/loop_bench.py --binary C:/path/notchlite.exe --suite development --enable-stt --vocabulary "RAII, std::move, iterators, reserve" --output C:/Temp/notch-dev
# Explicit subscription use: one fixed synthetic question batch, max 3 useful samples.
python tools/loop_bench.py --binary C:/path/notchlite.exe --suite holdout --enable-ai --output C:/Temp/notch-ai-final
# Explicit two-question seed-reuse probe: same total maximum3 useful samples and one static seed.
python tools/loop_bench.py --binary C:/path/notchlite.exe --enable-ai --warm-ai --output C:/Temp/notch-ai-reuse
```

Use a fresh output directory for each candidate and record its branch/commit with the report. Tune on `development`; use `holdout` only after freezing a candidate and review before merging. These are existing public/synthetic clips from earlier experiments: partitioning is prospective and **does not make them scientifically unseen**. Do not select or replace a fixture after seeing a candidate's output.

The default performs no service call. `--enable-stt` runs only pinned local WAV fixtures with the already installed Whisper runtime, once per variant. A nonempty glossary runs baseline first and glossary second with the same audio. It is not retained. `--enable-ai` separately calls one strict fixed-input diagnostic, with at most three useful `thread/sample` sends including retries and at most one static bootstrap turn. The cap is enforced before transport in Rust, and checked again in the report. No ASR output is sent to AI: stages are independent, not an end-to-end live-call test. No automatic retries of failed diagnostic processes.

Each report records binary/manifest hashes, profile/model/tier, ASR elapsed time, AI preparation/sample/first-response time when available, wall time, transcription, WER, term/negation presence, and unrelated glossary terms. C++ semantic criteria require human review; token/keyword matches do not certify correctness. Silence has an unexpected-word count instead of a misleading zero-reference WER. Zero unexpected words is the acceptance criterion for silence. Inspect per-fixture regressions and negations, not just mean WER.

The JSON `passed` flag and process exit code indicate successful execution, parseable diagnostics and the AI budget check. They **do not certify transcription quality or semantic correctness**. Review the quality fields, silence criterion and C++ rubric explicitly before accepting a candidate.

With `--warm-ai`, one invocation runs the fixed development question followed by the fixed holdout batch on the same protected static seed. Each question needs a fresh explicit submission, fresh context and a finite deadline. The diagnostic clears per-question buffers after each response and revokes the worker at the end. Production limits reuse to the same confirmed call and task for60 seconds after a result, and discards it on Stop, source/task changes or errors. No request or service poll runs while parked. This reduces repeated preparation; it does not guarantee faster model inference or a faster first response.

Windows memory is sampled every 50 ms for the diagnostic process and descendants: Whisper is included when observed; a newly spawned Codex daemon may also be included, a pre-existing shared daemon is excluded. Working set and private commit are distinct, sampled maxima, not allocation totals or exact OS peaks. This does not measure GPU VRAM, idle NotchLite, or total subscription usage. Very short processes may have no observation and report null. Cold/warm state and loading time affect comparisons; repeat only when a specific unresolved concern justifies it.

## Fixture provenance

`manifest.json` pins every complete WAV by SHA-256. English C++ phrases are original NotchLite synthetic offline TTS fixtures from iteration 16; no human call. Silence is generated zero PCM. These original assets follow Apache-2.0. The two normalized FLEURS clips are CC-BY-4.0, attributed to the Google FLEURS contributors, from the English test split mirrored by `mteb/fleurs` revision `c170aa8edef91f66587fc80354e143dfcc7aaaa6`, source IDs 1728 and 1972. Conversion to mono PCM16 and level normalization occurred before this iteration. References and selection are preserved in the manifest.

Sources: [Google FLEURS dataset](https://huggingface.co/datasets/google/fleurs), [dataset mirror](https://huggingface.co/datasets/mteb/fleurs), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

The glossary is an optional prompt bias, not guaranteed vocabulary and not a new recognition engine. Empty vocabulary retains `--max-context 0`. Nonempty vocabulary also enables bounded context224 because the pinned Whisper engine ignores initial prompts with context0. Baseline-versus-glossary is therefore a **combined treatment**, not an isolated causal measurement of prompt terms. Each audio chunk uses a fresh process, so no previous chunk transcript is carried forward. The model's own token budget can limit how much of a prompt is conditioned on. Compare the same audio before/after, including silence and unrelated terms. Keep it empty if it harms the actual material.
