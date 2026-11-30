# Confronto locale Whisper per una call C++

Data: 30 novembre 2026. Base applicativa: preview 0.1.14, commit `63d4d39`.

**Decisione misurata: mantenere Turbo Q5_0 sul percorso attuale.** Il Large-v3 completo non offre un vantaggio uniforme e richiede circa il doppio del tempo per segmento. Sui sei esempi C++ inglesi entrambi conservano 18/19 termini predefiniti, con errori diversi. Non è una classifica globale di tutti i modelli ASR, né un collaudo di una call reale.

## Risultati del campione fisso

| Gruppo | Clip | Turbo: modifiche/parole | Large-v3: modifiche/parole | Termini Turbo / Large | Mediana processo Turbo / Large |
| --- | ---: | ---: | ---: | ---: | ---: |
| EN FLEURS normalizzato | 6 | 4/87 | 3/87 | — | 1.154 s / 2.138 s |
| EN C++ sintetico | 6 | 13/90 | 12/90 | 18/19 · 18/19 | 1.215 s / 2.242 s |
| IT FLEURS originale | 12 | 7/159 | 8/159 | — | 1.224 s / 2.271 s |
| IT FLEURS Opus 24 k/−18 dB | 3 | 0/41 | 3/41 | — | 1.195 s / 2.169 s |
| IT C++ sintetico | 4 | 9/56 | 8/56 | 10/12 · 11/12 | 1.215 s / 2.260 s |

Le mediane misurano un processo Whisper per segmento, incluso caricamento del modello e inferenza. Il processo viene ricreato come nella produzione; una clip può produrre due segmenti. Sono esclusi cattura reale, attesa del parlato prima del segmento, rendering e AI. Latenza al primo testo nel replay è una quantità **modellata**, non un cronometro di una call. Non sommare le qualità dei diversi gruppi come se fossero un solo corpus omogeneo.

La ripetizione delle prime tre clip EN, quattro processi per modello, ha dato mediana 1,225 s Turbo e 2,229 s Large. Un warmup per modello è escluso dagli aggregati. Il test principale alterna quale modello viene eseguito per primo a ogni clip; non è una distribuzione randomizzata di lunghe call.

## Qualità tecnica e livello audio

I termini sono verificati con alias fissati **prima del riconoscimento**, come sequenze di token esatte. WER usa Levenshtein su parole Unicode NFKC/minuscole, separando punteggiatura e underscore. La grafia canonica può essere penalizzata: il parlato "R A I I" riconosciuto correttamente come `RAII`, oppure "C plus plus" come `C++`, non mantiene lo stesso numero di parole. Per questo WER e termini sono riportati separatamente.

- Turbo ha reso `RAII` correttamente ma ha scritto `constexpare` per `constexpr`.
- Large-v3 ha reso `constexpr` ma ha confuso `RAII` con "our AI".
- Entrambi hanno mantenuto i termini attesi su riferimenti lvalue/rvalue, smart pointer, std::move e invalidazione degli iteratori. Questo vale solo per le frasi sintetiche provate, non per qualsiasi pronuncia.

Le sei clip EN naturali sono le prime righe da 4–8 s fra le prime 100 del test `en_us`:3,4,7,10,14,18. Quattro originali hanno RMS PCM16 di circa 15–23 e picco 113–197: la soglia RMS 180 della segmentazione attuale non forma segmenti. Prima di qualunque inferenza sono state normalizzate **tutte e sei** le clip EN a picco−3 dBFS, con guadagno e hash registrati. Il gruppo EN quindi misura ingresso normalizzato; IT resta una regressione separata senza nuova normalizzazione.

La verifica indipendente ha letto il formato float32 sorgente e confrontato una seconda conversione con FFmpeg già presente. Il PCM differisce al massimo di un campione di quantizzazione; i livelli bassi non derivano da una doppia divisione 32767/32768. Nessuna soglia o livello installato è stato modificato. Il dato non dimostra che una specifica call Teams abbia lo stesso problema.

## Risorse del solo processo Whisper

| Contatore, massimo osservato nei processi primari | Turbo | Large-v3 |
| --- | ---: | ---: |
| Picco working set del processo |130,180 MiB |131,492 MiB |
| Private commit campionato ogni 20 ms |1725,914 MiB |2983,438 MiB |
| Allocazione modello riportata dal backend Vulkan |573,40 MB |1080,47 MB |

Working set e private commit Windows non sono la stessa quantità e non vanno sommati. L'allocazione modello è una ricevuta del backend, **non** una misura del picco VRAM totale. Sono esclusi GUI NotchLite, daemon/proxy Codex, altri processi e uso GPU complessivo. Il processo non resta residente fra segmenti. Nessuna nuova dipendenza o thread inattivo è stato aggiunto.

## Protocollo e provenienza

Il replay usa `Segmenter` e `merge` reali di `src/call_session.rs`: cap 6 s, pausa 600 ms, frame 100 ms, RMS 180, sovrapposizione 500 ms, un secondo finale di zeri. Il piccolo harness cambia soltanto marker di commento per `include!`; API esterne di audio/STT/AI sono stub che terminano se invocati. Lo snapshot Graphify ereditato è stato usato per orientamento, poi costanti e chiamanti sono stati letti direttamente perché i byte LF/CRLF di questo worktree non coincidono con lo snapshot precedente.

Inferenza: runtime esistente Subtitle Edit whispercpp-195 (CLI 1.9.5-dev), GPU 0 AMD Radeon RX 9070 XT, Vulkan, `--no-flash-attn`, thread 4, beam/best-of 5, max-context 0, audio-context 0, suppress-NST. Silero 6.2: minimo parlato 100 ms, silenzio 300 ms, padding 160 ms. Lingua `en` per ogni fixture EN, `it` per IT. Le variabili GGML_VK_, GGML_VULKAN_ e WHISPER_ARG_ sono escluse dal processo figlio. Ogni chiamata ha deadline 30 s e verifica ricevute di allocazione modello, backend Vulkan 0, device 0 e Flash Attention disabilitata.

Dati naturali: [Google FLEURS](https://huggingface.co/datasets/google/fleurs), CC BY 4.0, mirror `mteb/fleurs` alla revisione `c170aa8edef91f66587fc80354e143dfcc7aaaa6`. IT: le 12 righe già fissate nel ciclo precedente e tre trasformazioni Opus 24 k/−18 dB. Dati C++: sei frasi EN e quattro IT originali, Windows SAPI Zira/Elsa rate 1, WAV PCM16 mono 16 k,4,4–5,7 s; generazione solo su file, mai playback. TTS non è una prova di parlato umano, accenti o rumore conversazionale.

I pesi provengono dal [repository originale GGML](https://huggingface.co/ggerganov/whisper.cpp/tree/5359861c739e955e79d9a303bcbc70fb988958b1). [Large-v3](https://huggingface.co/openai/whisper-large-v3) e [Turbo](https://huggingface.co/openai/whisper-large-v3-turbo) sono varianti distinte: il modello completo non è semplicemente un livello di qualità garantito. Pesi/runtime non sono redistribuiti nel repository.

| File | Byte | SHA-256 |
| --- | ---: | --- |
| `ggml-large-v3-turbo-q5_0.bin` | 574041195 | `394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2` |
| `ggml-large-v3-q5_0.bin` | 1081140203 | `d75795ecff3f83b5faa89d1900604ad8c780abd5739fae406de19f23ecd98ad1` |
| `whisper-cli.exe` | 479744 | `1ef8f16edf2f8df429e7e1d18c9af073f66d594813e9aae739e5bdf015a61985` |

## Controlli, raw e limiti

Il [ricalcolatore](score_models.py) verifica ciascuna coppia primaria, hash PCM, modifiche di parola, termini e ricevute GPU prima di stampare aggregati. Sono state ricalcolate 62 coppie primarie complete, più 6 replay ripetuti. Processi primari 74, ripetizioni 8, warmup 2 e silenzio 2:86 invocazioni in tutto. Entrambi i silenzi hanno prodotto testo vuoto. Quattro asserzioni indipendenti dello scorer verificano distanza, Unicode, alias di termini e il rifiuto di "our AI" come RAII. Nessun Cargo o normale avvio dell'app era necessario per questi soli file di rapporto.

Raw, fixture e driver restano nella cartella locale di sviluppo, fuori dal repository pubblico. Gli hash consentono di confrontare quel materiale quando disponibile; lo scorer da solo non riscarica o riproduce l'inferenza.

- Manifest congelato: `10ff0f045e056c75a09ca509809facaa785a624b70230bdf09ef4c4d4c05a27f`
- Risultati grezzi: `934dc7466ce418ddb9a5583fda3b49b1ecde3a058bb61505c2b2fb17f23ca622`
- Driver: `03068ba16a87548c5a414672ea96dcd3ee4ee0578a1b6d47a1f87eea1dbbb144`

L'accuratezza generale EN/IT, la migliore architettura possibile, lo streaming di altri motori, la robustezza su call reali e il ritardo audio→suggerimento non sono stabiliti da questo campione. La raccomandazione resta il migliore compromesso verificato nel **percorso Whisper attuale**. Nessuna impostazione, modello attivo, audio di call o desktop è stato modificato/usato.

Un successivo [controllo del glossario ASR C++](CPP-HINT.md) ha scartato anche quel candidato: con il contesto realmente abilitato non recupera i termini mancanti e peggiora i negativi naturali. Il modello attivo resta invariato.
