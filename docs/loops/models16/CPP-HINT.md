# C++ nel prompt ASR: candidato scartato

Data: 30 novembre 2026. Questa prova cambia soltanto impostazioni del processo
Whisper sperimentale. Il contesto importato nel pannello è contesto AI;
non diventa automaticamente un suggerimento di vocabolario per il trascrittore.
Nessuna impostazione installata o sorgente dell'app è stata modificata.

## Prima prova: prompt ignorato

Dopo l'errore su `constexpr` nel campione Turbo abbiamo definito un glossario
statico e aggiunto `--prompt`, conservando il resto della configurazione di
produzione. `--max-context 0` però disabilita il condizionamento sul prompt:
la [fonte fissata](https://github.com/ggml-org/whisper.cpp/blob/d1be6fde11ac6e0407606b4e42fe72d34add8037/src/whisper.cpp#L7285)
lo include solo quando `n_max_text_ctx > 0`. Le dodici trascrizioni comuni
con/senza il glossario erano identiche. Questa non è una dimostrazione che
un glossario attivo sia inutile; era un trattamento non applicato.

## Seconda prova: controllo con contesto attivo

Abbiamo confrontato `--max-context 224` senza prompt con lo stesso valore
224 e il glossario. Pesi Turbo Q5_0, runtime Vulkan 195, device 0, lingua EN,
VAD, segmentazione Rust, beam/best 5 e thread 4 sono rimasti uguali fra i due
bracci. Il glossario non è stato adattato fra le prove:

> C++ terminology: RAII, lvalue, rvalue, references, ownership, std::move, unique_ptr, shared_ptr, make_unique, templates, template argument deduction, virtual dispatch, constexpr, std::vector, push_back, iterators, reserve, reallocation.

La scelta del candidato è successiva all'errore osservato: questa è una
prova di sviluppo, non una validazione cieca. Le due frasi aggiuntive erano
state fissate prima della prima inferenza e non sono state usate per scegliere
le parole del glossario; sono riutilizzate qui, non un nuovo corpus indipendente.

| Gruppo | Controllo 224: modifiche/parole | Con glossario: modifiche/parole | Termini controllo / glossario |
| --- | ---: | ---: | ---: |
| 6 domande EN C++ sintetiche |13/90 |9/90 |18/19 · 18/19 |
| 6 EN FLEURS normalizzati |4/87 |11/87 |— |
| 2 frasi tecniche aggiuntive |3/31 |5/31 |4/5 · 4/5 |

Le differenze di WER sulle sei domande derivano anche da grafie equivalenti;
non cresce il numero di concetti tecnici riconosciuti. `constexpr` rimane
errato sia nella domanda originale sia nella nuova frase. Nel negativo
naturale il candidato aggiunge una frase non presente, "And that's what I'm
saying.", dopo la corretta trascrizione del campione sulla variazione genetica.
Nessun termine del glossario assente nel riferimento è stato inserito nei sei
negativi naturali, ma questo contatore da solo non rileva frasi generiche inventate.
Entrambi i silenzi generano testo vuoto, con VAD attivo.

La mediana processo sui segmenti C++ era circa 1,299 s nel controllo e 1,297 s
con glossario; non ne deriva un vantaggio di latenza. La regressione naturale
e l'assenza di recupero dei termini motivano lo scarto. **Non aggiungere un
prompt ASR C++ al prodotto sulla base di questa prova.** Un nuovo approccio
richiederebbe corpus umano indipendente, controlli di livello/rumore e misure
aggiuntive, senza trasformare i suggerimenti di vocabolario in testo inventato.

## Evidenze e limiti

Il medesimo [scorer](score_models.py) ha ricalcolato le 28 righe primarie,
verificando riferimenti, hash PCM, alias, risultati e ricevute GPU. Sono stati
controllati separatamente i due output di silenzio e i termini inseriti nei
sei naturali. I raw non sono pubblicati; sono conservati nel workspace locale.
Queste sono clip sintetiche e read speech pubblico, non call o ascolto reale.
Il test non certifica il comportamento di altri prompt o motori.

- Glossario SHA-256: `a3a21bf18849ceca1d9fe0110ca650bcbf91f13d3345e76fd2329dd99cfc634a`
- Piano prima della seconda inferenza: `73c649d699e23a094abc66ad08e49766fe660aba27e39a3318f04863241950df`
- Risultati grezzi: `f22522d0293a4b42ea7e4d85018cf2fb15d68c94186e1ca4eefd2c0cc459caf7`
- Driver: `d5833d5772207e4eb481ee43bf8bf223e9a1954c73334013b8ab3f11a4d867ad`
