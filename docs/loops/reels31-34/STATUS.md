# NL31–NL34 — preview 0.1.31

5 dicembre 2026. Le quattro proposte approvate sono integrate nel branch `agent/reel-improvements-31-34`, sopra `agent/call-fast-coding`. Sono incrementi nativi indipendenti; nessun framework dei prodotti di riferimento è incorporato.

## Comportamento

- **NL31:** risposta in primo piano e trascrizione live sotto. «Domanda riletta» espande il testo AI originale completo, mantenendo selezione e copia. Solo l'esatto formato italiano/inglese in due sezioni viene separato; errori, formati sconosciuti o ambigui restano interi. Grafite e font restano nativi. Lettura 560×360 DIP; Controlli cresce temporaneamente a 560×440 per i campi, conservando la dimensione del lettore.
- **NL32:** footer Call/Coding/Focus e menu nativo Ctrl+K fuori dagli editor. Call apre solo il pannello, Focus apre la pagina esistente senza timer, Coding seleziona e ricorda una cartella locale. Apertura tramite PIDL, senza shell libera o esecuzione del repository. Percorsi remoti, device, stream, reparse e file eseguibili sono rifiutati. Durante cattura sono bloccati menu modali e Coding per non ostacolare il drenaggio audio; Call/Focus restano diretti.
- **NL33:** termini opzionali della sessione, massimo 512 byte UTF-8 senza controlli o separatori di riga. Campo bloccato durante attività, azzerato con Stop e mai salvato. Argomento Whisper unico con prefisso fisso. Vuoto mantiene il comando precedente con contesto 0; non vuoto abilita contesto 224, perché il motore fissato ignora i prompt a contesto 0. Nessuna cronologia fra subprocess dei segmenti. È un trattamento combinato contesto+prompt, sperimentale e vuoto per impostazione predefinita.
- **NL34:** [manifest e runner finito](../../../benchmarks/loop34/README.md), sei WAV fissati per hash, sviluppo e holdout separati, terminologia/negazioni/silenzio, tempi e memoria con ambito esplicito. AI solo con `--enable-ai`, massimo 3 invii utili inclusi retry e un seed statico; limite applicato prima del trasporto. Nessun tuning o merge automatico. Gli input AI sono sintetici fissi, distinti dall'ASR.

## Verifiche eseguite

- **292 test Rust**, build release locked/offline su input congelati; **7 test Python** del runner passati.
- **13 render nativi nascosti**: risposta, espansione, glossario/limite UTF-8, sorgente, controlli attivi/occupati, selezione, errori e ritorno alla lettura. Nessuna finestra mostrata, altro schermo letto, audio o microfono aperto. DPI nativo96; non è un collaudo di transizioni reali fra monitor/DPI.
- **12 esecuzioni ASR**, sei fixture per due varianti, runtime installato Whisper.cpp Vulkan195/Turbo Q5_0, lingua EN, glossario fissato `RAII, std::move, iterators, reserve`. Nessun audio personale o endpoint acquisito. I due silenzi restano vuoti in entrambi i bracci. Negazione `don't` preservata. Nessun termine estraneo controllato inserito.
- Il WER non migliora: move 0/0; frase pubblica naturale 1/15 in entrambi; vector 2/13 in entrambi (anche differenze di segmentazione `pushback`/`push back`); altra frase naturale 0/0. Termini tecnici controllati conservati in entrambi. Questo campione non giustifica un glossario automatico. Le clip erano già state valutate in precedenza, quindi non sono un corpus scientificamente inedito.
- Tempi ASR sulle quattro clip parlate: baseline 1,227–1,398 s, con glossario 1,171–1,827 s; caricamento per subprocess incluso. Singola esecuzione per variante, ordine baseline prima: non dimostra un vantaggio di velocità.
- **Una prova AI sintetica C++**, GPT-6.2 Sol/Fast, una richiesta utile + un seed. Preparazione 5,491 s, campionamento 5,210 s, prima risposta 10,722 s. Contenuto controllato anche da un revisore separato: move non esegue lo spostamento, stato valido ma non specificato, vecchio end invalidato senza riallocazione, tutti gli iteratori invalidati con riallocazione, cicli forti e weak_ptr::lock corretti. `xvalue` sarebbe più preciso di `rvalue`. Non certifica call reali o tempi garantiti.

Il flag JSON `passed` riguarda esecuzione/diagnostica/budget: non certifica qualità semantica. La rubrica e i segnali di qualità richiedono revisione separata.

## Memoria e leggerezza

Nessuna nuova dipendenza o timer permanente. Release 2.707.456 byte, +28.672 rispetto alla 0.1.30. Le prove ASR campionano ogni 50 ms processo diagnostico e discendenti, incluso Whisper quando osservato: massimo working set campionato circa 148–199 MiB sulle clip parlate; private commit circa 1,69–1,73 GiB. Sono contatori diversi: il commit non è RAM fisica residente. VRAM esclusa. Le prove non misurano il profilo UI inattivo o una call reale; un daemon Codex già attivo resta fuori dall'albero misurato. Nessuna promessa di RAM totale minima deriva da questi numeri.

## Revisione e consegna

Revisioni incrociate separate hanno individuato e verificato le correzioni di menu modali durante cattura, glossario oltre Stop, prompt ignorato con contesto 0 e identificazione del glossario nei risultati. Controllo visuale indipendente sulle fixture senza sovrapposizioni rilevanti. Mappa Graphify aggiornata via AST locale: 59 file, 2730 nodi, 7289 archi; zero token LLM aggiuntivi.

SHA-256 release: `edbc14f50ef9b9d6932b6de1f38cfff9eaa53f9b0351fab2d0d3a044dbb84e85`.

Copia installata aggiornata soltanto ad app chiusa, con backup 0.1.30 e confronto hash. Impostazioni, posizione/dimensione pannello e manifest Whisper invariati. App normale non avviata; desktop non usato. Non è stato eseguito un collaudo Discord/Teams o una verifica dal vivo della cartella Coding.

## Immagini e riferimenti

Render dello stesso codice e dei controlli nativi, con testo sintetico; non sono fotografie del desktop né concept generati.

![Lettura 0.1.30](../../design/reels31-34/before-reader.png)
![Lettura 0.1.31](../../design/reels31-34/after-reader.png)
![Risposta in primo piano](../../design/reels31-34/response.png)
![Controlli e termini temporanei](../../design/reels31-34/controls.png)

Ispirazioni verificate: [Gestalt](https://gestalt.stream/) (direzione UI, nessun codice/asset copiato); [Atticus Windows MIT](https://github.com/FindlayHi/atticus-windows/tree/657cc26d9cac48ce6951958fc4b2b519787a0af6) (azioni esplicite); [Yogurt MIT](https://github.com/FrigadeHQ/yogurt/tree/be6beeb6ebc08e2eb7325d660d0a3450a2372ad0) (termini come indizi, nessun nuovo motore); [Harness2 Apache-2.0](https://github.com/google-research/harness2/tree/6868817518876de8fd170c6a8354daca273b6191) (metodo finito di confronto, nessun servizio incorporato). [Condizionamento del prompt Whisper fissato](https://github.com/ggml-org/whisper.cpp/blob/d1be6fde11ac6e0407606b4e42fe72d34add8037/src/whisper.cpp#L7285). Le liste private dei salvati non sono pubblicate.
