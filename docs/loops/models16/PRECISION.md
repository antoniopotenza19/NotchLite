# Precisione Turbo Q8_0: nessun vantaggio nel campione EN

Data: 30 novembre 2026. Ultimo controllo circoscritto del ciclo: pesi diversi,
stessa architettura Turbo e medesimo motore. **Non promuovere Q8_0 in questa
configurazione:** le dodici trascrizioni sono identiche a Q5_0 e il processo
richiede più tempo e memoria. Nessun modello attivo o impostazione è cambiato.

## Provenienza e confronto

Il file `ggml-large-v3-turbo-q8_0.bin` è presente nel
[repository GGML alla stessa revisione](https://huggingface.co/ggerganov/whisper.cpp/blob/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-large-v3-turbo-q8_0.bin),
`5359861c739e955e79d9a303bcbc70fb988958b1`. Metadati e hash LFS sono stati
verificati prima del download. È stato scaricato solo il dato del modello;
nessun nuovo runtime o eseguibile è stato installato.

- Dimensione: 874.188.075 byte.
- SHA-256: `317eb69c11673c9de1e1f0d459b253999804ec71ac4c23c17ecf5fbe24e259a1`.

Sono stati riutilizzati esattamente i tredici segmenti EN del
[confronto precedente](BENCHMARK.md): sei clip FLEURS normalizzate e sei frasi
C++ sintetiche, con riferimenti e alias invariati. Il replay PCM è stato
confrontato anche con il payload dei WAV effettivamente inviati al runtime.
Lingua `en`, Vulkan 195, device 0, no Flash Attention, thread 4, beam/best 5,
`--max-context 0`, nessun prompt: cambia soltanto il file dei pesi Turbo.
Un warmup escluso, tredici processi primari e un silenzio completano quindici
invocazioni. Nessun desktop, microfono, playback o audio di call.

| Gruppo | Turbo Q5_0 | Turbo Q8_0 | Termini Q5 / Q8 | Mediana processo Q5 / Q8 |
| --- | ---: | ---: | ---: | ---: |
| 6 clip EN FLEURS normalizzate | 4/87 modifiche/parole | 4/87 | — | 1,154 s / 1,688 s |
| 6 frasi EN C++ sintetiche | 13/90 | 13/90 | 18/19 · 18/19 | 1,215 s / 1,668 s |

Tutte e dodici le stringhe trascritte sono identiche alla baseline Q5_0,
non soltanto i conteggi. `constexpr` resta reso come `constexpare`.
Il silenzio produce testo vuoto. La maggiore precisione dei pesi non risolve
quindi **questo** errore; ciò non basta ad attribuirne la causa alla potatura
del decoder, al vocabolario o alla pronuncia TTS. FP16 e altri corpus non sono
stati valutati da questa prova.

## Risorse e limiti

| Contatore, massimo nei soli processi primari EN | Q5_0 | Q8_0 |
| --- | ---: | ---: |
| Picco working set | 129,988 MiB | 158,441 MiB |
| Private commit campionato ogni 20 ms | 1725,488 MiB | 2040,410 MiB |
| Allocazione modello indicata da Vulkan | 573,40 MB | 873,55 MB |

Private commit e working set non si sommano. L'allocazione modello non è
il picco VRAM totale. GUI, daemon/proxy Codex e altri processi sono esclusi.
Le mediane includono caricamento e inferenza del singolo processo, non la
latenza del parlato né il suggerimento AI. Un solo passaggio successivo alla
baseline non dà una distribuzione statistica dei tempi.

Questa selezione è posteriore all'errore osservato su `constexpr`: prova di
sviluppo mirata, non valutazione cieca. Il gruppo EN è normalizzato e le
frasi tecniche sono sintetiche; non si conclude che Q5_0 e Q8_0 siano sempre
equivalenti. Il [ricalcolatore](score_models.py) ha verificato le dodici
coppie, riferimenti, hash PCM, termini e ricevute GPU, senza usare rete o audio.
I raw restano nel workspace locale, fuori dal repository pubblico.

- Metadati sorgente SHA-256: `80d20a2a5c8c73d8736be345f27fbfe38d759f1f24c21c262f2a61ba99e036fe`
- Risultati SHA-256: `fa6673a54ef035075f77868fb52e11d7965981ad1e9f0bed24bb5fb01ec6e9fa`
- Driver SHA-256: `984f278fb43aa2f8089f1f7aec2acc9861ee43155af81122affd9a1d383ff0d8`
