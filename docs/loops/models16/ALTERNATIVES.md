# Modelli ASR candidati — inglese tecnico, italiano e C++

Ricerca su fonti primarie consultate il **30 novembre 2026**. Questo documento
non contiene nuovi benchmark, installazioni o prove su audio. Le prestazioni
locali del confronto Whisper sono nel rapporto separato del loop.

La successiva precisazione dell’utente indica una call nei prossimi giorni,
probabilmente **in inglese**. La priorità diventa quindi l’inglese tecnico,
mantenendo distinto il confronto italiano già disponibile.

Per la call conviene conservare il profilo già verificato finché
un candidato non supera il confronto sullo stesso hardware. Nessuna fonte
letta stabilisce quale modello sia globalmente migliore per domande C++ in
italiano con termini inglesi, né misura questa particolare call.

## Priorità per la call probabilmente inglese

1. Confrontare prima Turbo e Full Large-v3 sullo stesso motore, aggiungendo
   domande C++ in inglese e impostando la lingua della singola prova.
2. Per un nuovo motore, provare **Nemotron Speech Streaming EN 0.6B**:
   è inglese, cache-aware e dispone di GGUF ufficiale. La card della variante
   3.5 raccomanda la versione EN per l’inglese puro. La sua licenza è NVIDIA
   Open Model License, distinta da OpenMDW-1.1 del modello 3.5 multilingue.
   [Card EN](https://huggingface.co/nvidia/nemotron-speech-streaming-en-0.6b),
   [raccomandazione della card 3.5](https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b).
3. **Parakeet TDT v2** è specificamente inglese e CC BY 4.0. Tuttavia la
   raccolta ufficiale letta non offre un GGUF, mentre v0.3.0 del runtime
   elenca esplicitamente v3: la conversione/supporto v2 resta da verificare.
   **v3** ha invece un GGUF ufficiale pronto per il confronto nativo, utile
   anche se la call mescola italiano e inglese. Nessuno dei due è streaming
   cache-aware nel percorso CLI file qui documentato. [Card v2](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v2),
   [CLI v0.3.0](https://github.com/NVIDIA/NeMo-Speech.cpp/blob/v0.3.0/docs/cli.md#transcribe-audio).
4. Distil-Whisper Large-v3.5, inglese e MIT, diventa un candidato valido per
   una futura prova senza cambiare famiglia di motore. La sua card documenta
   l’integrazione Whisper.cpp; ciò non sostituisce la verifica dell’artefatto
   quantizzato e del runtime preciso. [Card v3.5](https://huggingface.co/distil-whisper/distil-large-v3.5).

## Candidati e compatibilità effettiva

| Candidato | Lingue e tipo di inferenza | Percorso sul PC Windows/AMD | Licenza dichiarata e decisione |
| --- | --- | --- | --- |
| **Whisper Large-v3 / Large-v3-Turbo** | Multilingue, italiano incluso. Turbo riduce il decoder da 32 a 4 layer; la scheda dichiara un compromesso qualità/velocità. | La famiglia è già quella di `whisper.cpp`; il backend Vulkan è cross-vendor. Confrontare i pesi GGML quantizzati usando lo stesso runtime già verificato, senza cambiare motore. | Il repository OpenAI dichiara MIT per codice e pesi; anche `whisper.cpp` è MIT. La metadata della card HF Large-v3 riporta Apache-2.0: conservare la provenienza e i termini dell'artefatto esatto prima di redistribuirlo. **Primo confronto misurabile ora**, senza presumere che Full vinca. [Turbo](https://huggingface.co/openai/whisper-large-v3-turbo), [Large-v3](https://huggingface.co/openai/whisper-large-v3), [licenza upstream](https://github.com/openai/whisper#license), [Vulkan](https://github.com/ggml-org/whisper.cpp#vulkan-gpu-support). |
| **Parakeet TDT 0.6B v3** | Italiano fra 25 lingue; rilevamento automatico. Modello transducer per trascrizione efficiente, distinto dai modelli streaming cache-aware. | La card offre un GGUF Q8_0 e rimanda al runtime ufficiale **NeMo-Speech.cpp**. Quest'ultimo documenta Windows e Vulkan: non è corretto descrivere ogni percorso Parakeet come esclusivamente Linux/CUDA. Il percorso originale NeMo resta documentato per Linux/NVIDIA. Non funziona sostituendo semplicemente il file del modello nel CLI Whisper. | Pesi CC BY 4.0; runtime nativo Apache-2.0 e avvisi dei componenti terzi. **Primo motore alternativo da provare in isolamento**; compatibilità locale, memoria e qualità tecnica non verificate qui. [Card originale](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3), [runtime ufficiale](https://github.com/NVIDIA/NeMo-Speech.cpp). |
| **Nemotron 3.5 ASR Streaming 0.6B** | La card classifica `it-IT` tra le lingue pronte alla trascrizione. Streaming cache-aware nativo, con configurazioni di chunk da 80 a 1120 ms; lingua esplicita oppure automatica. | La card offre GGUF Q8_0 e lo stesso runtime nativo ufficiale. Windows/Vulkan sono percorsi documentati dal runtime, ma non testati in questo progetto. Richiede un adapter e gestione dello stato incrementale, non solo nuovi pesi Whisper. | Card: OpenMDW-1.1; runtime Apache-2.0. **Candidato prioritario per un successivo loop sulla latenza streaming**. I numeri pubblicati su H100 e le dimensioni dei chunk non sono la latenza audio→testo della RX 9070 XT. [Card](https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b), [build Windows/Vulkan](https://github.com/NVIDIA/NeMo-Speech.cpp/blob/main/docs/build.md#windows). |
| **Qwen3-ASR 0.6B / 1.7B** | Italiano incluso; riconoscimento multilingue e supporto a contesto/hotword. Le card native Transformers e il repository descrivono inferenza offline/streaming; il percorso streaming del pacchetto `qwen-asr` è documentato tramite vLLM. | Non è un checkpoint caricabile da `whisper.cpp`. Servono nuovo decoder, tokenizzazione e backend. Gli esempi CUDA non provano un percorso funzionante Windows/AMD. Nessun runtime locale AMD di questa famiglia è stato provato qui. | Card dei checkpoint HF nativi: Apache-2.0. **Candidato successivo di qualità contestuale**, soprattutto se la trascrizione dei termini tecnici resta il limite; nessuna promessa di RAM o velocità. [Card nativa](https://huggingface.co/Qwen/Qwen3-ASR-1.7B-hf), [repository e streaming](https://github.com/QwenLM/Qwen3-ASR#streaming-inference). |
| **Canary 1B v2** | Italiano fra 25 lingue; trascrizione e traduzione vocale. | La card presenta NeMo/Transformers e l'integrazione NeMo Linux/NVIDIA, con almeno 6 GB RAM dichiarati per il caricamento. Non è supportato dal CLI Whisper esistente; non è documentato nell'elenco corrente dei modelli ASR del runtime NeMo-Speech.cpp letto qui. | Pesi CC BY 4.0. **Priorità inferiore per la call imminente**: maggiore cambiamento di motore e risorse, senza prova locale di vantaggio. [Card e requisiti](https://huggingface.co/nvidia/canary-1b-v2). |

Il README di NeMo-Speech.cpp descrive CLI, C ABI e backend nativi; la guida
Windows contiene anche il percorso Vulkan. Questo è supporto documentato,
**non** una verifica del driver o del modello sulla macchina dell'utente.
Prima di qualsiasi futura esecuzione occorre scegliere versione e artefatto
esatti, verificare hash/avvisi e fare la prova su file isolati. La ricerca non
ha eseguito gli installer mostrati upstream e non ha modificato PATH o driver.
[Guida Windows](https://github.com/NVIDIA/NeMo-Speech.cpp/blob/main/docs/build.md#windows),
[distribuzione e verifica manuale](https://github.com/NVIDIA/NeMo-Speech.cpp/blob/main/docs/install.md#manual-verification).

## Esclusioni e limiti delle inferenze

- **Distil-large-v3 non è multilingue**: la sua card lo presenta come parte
  della serie inglese. È pertinente al nuovo scenario inglese; le sue misure
  non permettono di promuoverlo per una call italiana. [Card originale](https://huggingface.co/distil-whisper/distil-large-v3).
- DirectML/WinML offre un percorso Windows su hardware compatibile, ma la sua
  disponibilità non dimostra che un particolare export ONNX ASR, i relativi
  operatori e il decoder streaming funzionino. Non equivale a convertire
  automaticamente una pipeline CUDA in una pipeline AMD. [Documentazione ONNX Runtime](https://onnxruntime.ai/docs/execution-providers/DirectML-ExecutionProvider.html).
- Le classifiche dei produttori usano corpus, decoder, precisione e hardware
  diversi. Non consentono di dedurre una graduatoria locale C++/italiano.
  Dimensione dei pesi, picco RAM, VRAM e ritardo al testo stabile sono misure
  distinte. Una risposta AI corretta non dimostra una trascrizione fedele.

## Ordine dei prossimi esperimenti

1. **Stesso motore e dati**: Turbo Q5 e Full Large-v3 quantizzato, decoder/VAD
   invariati; confronto con la baseline italiana e con un set tecnico fisso.
   Non sostituire il profilo in uso prima del risultato.
2. **Termini tecnici**: misurare separatamente errori di parola e conservazione
   dei concetti, con alias dichiarati prima di leggere le ipotesi: per esempio
   C++/«C più più», RAII, move semantics, `unique_ptr`, template, lvalue/rvalue.
   Le voci sintetiche non rappresentano pronuncia o rumore di una call reale.
3. **Streaming nativo**: testare Nemotron 3.5 e Parakeet su file, prima in CPU
   e poi nel backend nativo scelto. Misurare primo testo stabile, correzioni
   delle ipotesi, endpoint, consumo residente e rilascio su Stop. I chunk da
   80 ms sono una configurazione, non un impegno di risposta in 80 ms.
4. **Contesto ASR separato**: confrontare eventuali prompt/hotword con assenza
   di prompt, includendo silenzio e frasi senza quei termini per rilevare
   inserimenti indebiti. Il contesto TXT attuale del pannello alimenta le
   risposte AI: **non diventa automaticamente un glossario acustico Whisper**.

Nessun desktop, microfono, audio di call, riproduzione, nuovo eseguibile o
modello è stato usato da questa ricerca. La scelta immediata resta affidata
ai benchmark del loop, non a una preferenza ricavata dal nome del modello.


## Artefatti nativi individuati per una successiva prova

Metadati letti dalle API ufficiali GitHub/Hugging Face il 30 novembre 2026;
nessun archivio, modello o eseguibile è stato scaricato/eseguito da questa
ricerca. Il digest GitHub è un’impronta pubblicata, non una firma. Prima
dell’esecuzione va confrontato con i byte effettivamente ricevuti.

**Runtime stabile:** [NeMo-Speech.cpp v0.3.0](https://github.com/NVIDIA/NeMo-Speech.cpp/releases/tag/v0.3.0),
pubblicato il 30 ottobre 2026; tag annotato risolto al commit
`20999cc921d2b14aa58708f61756a8b2e787ba20`. Il ramo main osservato era
`e790e463b2913cff9f989a3df224c587f14b4c5c`; non viene usato come pin di release.

| Archivio Windows x64 | Byte | SHA-256 pubblicato |
| --- | ---: | --- |
| [Vulkan v0.3.0](https://github.com/NVIDIA/NeMo-Speech.cpp/releases/download/v0.3.0/nemo-speech-0.3.0-windows-x86_64-vulkan.zip) |22417032|`72b3b8b41bfe2be0320eff4e9d310594e4f99deefcde4a157799a039656963ce`|
| [CPU v0.3.0](https://github.com/NVIDIA/NeMo-Speech.cpp/releases/download/v0.3.0/nemo-speech-0.3.0-windows-x86_64-cpu.zip) |8694509|`4ed9740e361e4653f56c3dce7d1e81883a1c8b831c1bd7d01567fff1130b5b05`|

| Modello GGUF ufficiale Q8_0 | Revisione HF | Byte | SHA-256 LFS |
| --- | --- | ---: | --- |
| [Nemotron EN](https://huggingface.co/nvidia/nemotron-speech-streaming-en-0.6b/resolve/ebe59e5a817142986528bbbee5dba8db7b38ed50/nemotron-speech-streaming-en-0.6b.q8_0.gguf) |`ebe59e5a817142986528bbbee5dba8db7b38ed50`|699872960|`d9a01898d2a611c8764e23a1c2f45e70bbd5a425dc4de93692ac951dd603812d`|
| [Nemotron 3.5 multilingue](https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b/resolve/ea30d66debe3740a08b573244286791d423d6b3e/nemotron-3.5-asr-streaming-0.6b.q8_0.gguf) |`ea30d66debe3740a08b573244286791d423d6b3e`|742090464|`3fc991d3badad7277c11030a7519832cddaf2057aafed6d4b25147e953a070b1`|
| [Parakeet v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3/resolve/541d1f99c6b0c3cd0b11a95167540bb8edefd82b/parakeet-tdt-0.6b-v3.q8_0.gguf) |`541d1f99c6b0c3cd0b11a95167540bb8edefd82b`|713975456|`e3880d0aaaaf2c308ea2c35016b2b895c423eb3fda924c1b463d1c19b7f4d32e`|

La [CLI fissata](https://github.com/NVIDIA/NeMo-Speech.cpp/blob/20999cc921d2b14aa58708f61756a8b2e787ba20/docs/cli.md#select-a-backend)
documenta selezione automatica, override esplicito `vulkan:0`/`cpu` e
`doctor` per backend compilati e dispositivi rilevati. Un futuro benchmark
deve verificare il dispositivo effettivo e non considerare `auto` come prova
di uso della RX 9070 XT. Il valore di indice non va trasferito ciecamente dal
CLI Whisper. I percorsi a un GGUF locale esistente evitano il pull automatico
del modello predefinito.

Il comando file con `--stream` alimenta il riconoscitore in chunk da 160 ms;
non equivale a riprodurre la temporizzazione reale della call. Parakeet TDT
rifiuta quella modalità. Non usare `--live`, che attiva il microfono, né
`serve --open`, che apre il playground. Nessuna di queste operazioni è stata
eseguita. Le API native esistono, ma adattamento del contratto e rilascio
su Stop richiedono prove prima dell’integrazione in NotchLite.
