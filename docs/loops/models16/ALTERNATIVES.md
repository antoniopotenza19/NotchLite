# Modelli ASR candidati — italiano e termini C++

Ricerca su fonti primarie consultate il **30 novembre 2026**. Questo documento
non contiene nuovi benchmark, installazioni o prove su audio. Le prestazioni
locali del confronto Whisper sono nel rapporto separato del loop.

Per la call imminente conviene conservare il profilo già verificato finché
un candidato non supera il confronto sullo stesso hardware. Nessuna fonte
letta stabilisce quale modello sia globalmente migliore per domande C++ in
italiano con termini inglesi, né misura questa particolare call.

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

- **Distil-large-v3 non è la scorciatoia multilingue**: la sua card lo presenta
  come parte della serie inglese. La velocità dichiarata sul relativo corpus
  non lo rende una scelta per una call italiana. [Card originale](https://huggingface.co/distil-whisper/distil-large-v3).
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
