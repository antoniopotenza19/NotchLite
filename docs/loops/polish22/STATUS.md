# Ciclo 22 — interazioni stabili e lettura live, 0.1.21

Branch `agent/panel-interaction-polish`, base `agent/cross-monitor-panel`.
Il coordinatore ha distribuito lettura e implementazione fra timer della
notch, gesti del pannello call, testo live e revisione indipendente.
Il ciclo ha seguito problema concreto → correzione → regressione → review
→ gate su input congelati. Nessun servizio mantiene il lavoro in esecuzione
quando questa chat è inattiva.

## Miglioramenti

- **Notch:** un WM_TIMER già in coda poteva annullare una nuova attesa e
  chiudere subito dopo riapertura o tasto. Ogni riduzione usa ora la scadenza
  monotona più recente; eventi anticipati attendono il tempo residuo e quelli
  annullati non chiudono. Restano 250 ms all'uscita, 3s dopo apertura e 5 s
  rinnovati dalla tastiera, con editor/drag/keep_open protetti.
- **Esc e pannelli:** un resize annullato poteva salvare l'altezza visibile
  invece di quella desiderata, ad esempio 768 al posto di 900 DIP. Inoltre
  la dashboard ridotta da un resize call poteva restare stretta: 420→800 px
  della call facevano passare la dashboard da 480 a 352 px. Lo snapshot ripristina
  preferenze, posizione e rettangolo del peer ancora posseduto. Errori di
  ripristino nascondono e richiedono l'arresto. Una vera revoca cancella lo
  snapshot; un successivo evento di fine gesto non riapplica dati vecchi.
- **Copia del testo live:** prima WM_SETTEXT perdeva la selezione a ogni
  segmento. Ora conserva l'intervallo quando tutto il prefisso fino alla
  selezione resta uguale, usando posizioni UTF-16 complete e confini delle
  coppie surrogate. Una selezione attiva sospende il segui-coda. Testo
  sostituito o tagliato cancella la selezione per evitare parole diverse.
  LF/CRLF hanno un payload Windows coerente; raw ASR ed export non cambiano.
- **Layout:** i soli cambi di testo, contatori e diagnostica non riposizionano
  tutti i controlli o reimpostano i rettangoli degli editor. Prima apertura,
  passaggio Lettura/Controlli e normali callback dimensione/DPI gestiscono
  ancora la geometria. Non si introduce una cache generica dei controlli.

Il recupero della selezione legge il vecchio testo solo con una selezione
non vuota, con limite di 131072 unità native che copre le view call. Un dettaglio
dashboard composto più grande cancella la selezione, senza allocare più storia.
La direzione di una selezione inversa non è ricostruita da EM_GETSEL; lo scopo
è conservare l'intervallo da copiare, senza nuovi comandi clipboard.

## Verifiche e revisione

**246 test e build release GNU locked/offline passati** su sorgenti congelati.
Il primo gate completo è passato; il finale è stato ripetuto dopo una
correzione del solo commento sul limite di lettura, per far corrispondere
esattamente le impronte del pacchetto. Restano gli avvisi preesistenti di
codice non utilizzato e deprecazione, senza aggiungere dipendenze.

Nove nuove regressioni usano le decisioni di produzione: eventi timer vecchi,
annullamento e residui sotto 1 ms; preferenze ritagliate dal monitor, peer
480→352→480 e fine gesto dopo revoca; CRLF/LF, emoji, selezioni oltre 65535
unità, prefisso modificato e storia tagliata. Sono test puri, non un replay
degli eventi Win32 su schermi reali.

[La review indipendente](REVIEW.md) ha individuato il ripristino incompleto
della dashboard durante il ciclo e l'incoerenza del commento sul limite di
lettura; entrambi corretti. Ha anche confutato il sospetto di testo congelato
durante un drag: i dati arrivano tramite apply_call indipendentemente dal
refresh della disposizione. Nessun rilievo concreto aperto nel perimetro letto.

- [Validazione, impronte, versione e binario](VALIDATION.json).
- [Installazione sanitizzata](INSTALLED.json): copia 0.1.20 chiusa aggiornata
  alla 0.1.21 con backup e hash verificati; impostazioni, Whisper e layout
  invariati. Nessun processo utente interrotto o GUI avviata.
- [Privacy metadata](PRIVACY-METADATA.json): richiesta supportata dall'OS e
  DWM attivo; nessuna affinità applicata a finestra reale o condivisione provata.
- Graphify AST locale aggiornato: 54 sorgenti, 2495 nodi, 6522 archi, zero token LLM
  aggiuntivi. La mappa iniziale aveva 50/53 hash corrispondenti nel nuovo checkout;
  i flussi cambiati sono stati letti direttamente, poi rimappati.
- Famiglia/caratteri grafite conservati; la prova GDI su DC in memoria resta
  storica nel [ciclo precedente](../float21/FONT-METADATA.json).

## Limiti e prossima prova utile

Nessun desktop, screenshot, microfono, audio di call, clipboard o nuova
richiesta AI usati durante questo ciclo. Non sono state misurate RAM/CPU,
accuratezza ASR o latenza AI. Il minor numero di riposizionamenti è una
proprietà del codice, non un risultato di un benchmark.

Eventi timer reali, Esc durante drag/resize, selezione/copia durante nuovi
segmenti, DPI fra monitor e resa visiva restano da osservare nell'uso. La
richiesta Windows di esclusione dalle catture è conservata, senza promessa
di invisibilità in ogni client: [limiti](../../SCREEN-PRIVACY.md).

## Contratti Windows consultati

- [KillTimer: messaggi già in coda](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-killtimer).
- [Operazioni sul testo EDIT](https://learn.microsoft.com/en-us/windows/win32/controls/edit-controls-text-operations).
- [EM_GETSEL e posizioni complete](https://learn.microsoft.com/en-us/windows/win32/controls/em-getsel).
- [EM_SETSEL](https://learn.microsoft.com/en-us/windows/win32/controls/em-setsel).

La direzione grafite già approvata è conservata. La lettura UI e il report
seguono Emil Design Engineering, con tabella Before/After/Why nella review;
il metodo di correzione rimane il Ponytail del progetto.
