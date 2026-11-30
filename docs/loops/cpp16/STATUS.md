# Secondo ciclo: modello ASR e call C++ in inglese

**Decisione: mantenere Whisper Turbo Q5_0 Vulkan per la preparazione attuale.**
Il confronto sullo stesso piccolo campione inglese copre quattro profili,
con segmenti, riferimenti e alias tecnici fissati. Non stabilisce un migliore
universale. [Whisper](../models16/BENCHMARK.md), [motori nativi](../models16/NATIVE.md),
[glossario scartato](../models16/CPP-HINT.md).

| Profilo | Concetti C++ /19 | Mediana processo per segmento C++ |
| --- | ---: | ---: |
| Turbo Q5_0 |18|1,215 s|
| Large-v3 Q5_0 |18|2,242 s|
| Nemotron EN Q8_0 |16|1,540 s|
| Parakeet v3 Q8_0 |16|0,725 s|

I tempi includono avvio/caricamento/inferenza del processo, escludono attesa
per accumulare parlato, display e AI. Parakeet è più rapido ma perde termini
critici nel campione; Large non dà un vantaggio uniforme. I diversi motori
usano decoder/precisioni diversi: si confrontano profili pratici. I report
separano working set, private commit e GPU, senza sommarli come RAM totale.

Il glossario acustico è stato provato e scartato: con contesto realmente
attivo non recupera il termine mancante e peggiora il parlato naturale,
anche introducendo una frase assente. Il contesto C++ importato nell'app
resta destinato all'AI testuale, non al trascrittore.

## Preparazione concreta

Preview **0.1.15**, branch `agent/cpp-call-ready`: nuovo selettore nativo
**Profilo / IT / EN / Auto** accanto alla sorgente in Controlli. **EN · English**
applica inglese al trascrittore e ai suggerimenti live della nuova call.
Non riscrive il profilo del runtime. Prima la lingua era fissa italiana
anche nei suggerimenti; questo impediva una preparazione corretta della call.
Per generare risposte serve **Trascrivi + AI**. [Passaggi](../../CPP-CALL.md),
[file di contesto](../../cpp/CPP-CALL-CONTEXT.txt).

Sono passati **203 test** e release GNU. La prova sintetica effettiva con
trascrizione cumulativa ha risposto in inglese a tre domande: smart pointer,
std::move e iteratori di vector. La lettura tecnica delle tre risposte non
ha rilevato errori. Ha risposto alla domanda più recente, senza ripetere
quelle precedenti. Modello osservato: `gpt-6.1-sol`.

Tempi osservati: prima risposta 9701 ms dalla richiesta (3207 ms di
preparazione, 6459 ms del campione); successive 4489 e 4569 ms. Stop 51 ms,
risultati logici ripuliti. Non sono risposte istantanee, una distribuzione
statistica o un benchmark end-to-end della call. Codice suggerito non eseguito.
[Hash, domande, risposte e limiti](VALIDATION.json).

La revisione indipendente del codice e quella dei risultati modello hanno
report separati. Graphify è stato aggiornato localmente sul sorgente finale,
senza backend LLM o rete. La CI Windows è un gate distinto disponibile nella
PR del branch. Nessun desktop, microfono o audio reale della call è stato usato.
La precedente installazione resta invariata; è preparato un pacchetto separato.
