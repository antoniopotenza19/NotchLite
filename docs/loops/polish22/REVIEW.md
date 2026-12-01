# Revisione indipendente — ciclo 22

Il revisore `review22` ha letto il diff rispetto a `e96df2d`, i chiamanti e
le regressioni. Nessuna modifica al prodotto, esecuzione Cargo, finestra,
audio o desktop effettuata dal revisore. Metodo: [Ponytail Review](../../../.agents/skills/ponytail-review/SKILL.md).

## Perimetro e risultato

Lettura di avvio/tray/hover/tastiera della notch e di ogni armamento del timer
di riduzione; snapshot dei gesti, cancellazione e rollback del pannello call;
DPI/topologia e dashboard collegata; aggiornamento del testo read-only,
selezione UTF-16, scorrimento e decisione di rifare il layout.

**Nessun rilievo concreto aperto nel perimetro modificato**, dopo le
correzioni descritte sotto. Idoneo a preview sperimentale subordinata al
gate del coordinatore. [Validazione e impronte del coordinatore](VALIDATION.json)
registrano test/build; questo report non li attribuisce al revisore.

## Problemi individuati e risolti

- Un vecchio WM_TIMER già in coda poteva annullare il timer appena rinnovato
  e anticipare la riduzione dopo un nuovo avvio o un tasto. Il termine
  monotono fa attendere fino all'ultima scadenza; eventi annullati sono ignorati.
  Le due regressioni simulano reset, cancel e residui inferiori a 1 ms usando
  la stessa decisione richiamata dal gestore nativo.
- Escape durante un resize partito da un pannello già adattato al monitor
  poteva salvare l'altezza visibile al posto di quella desiderata: 900 DIP
  ridotti a 768 su un monitor basso. La snapshot conserva preferenza,
  posizione, monitor e flag di scrittura; un rettangolo finale invariato
  ripristina lo stato senza persistere una misura transitoria.
- La prima correzione del gesto non ripristinava la dashboard ridimensionata
  durante WM_SIZING. Il revisore ha ricostruito il caso su 1200 px: call 420→800,
  dashboard 480→352; Escape deve riportare anche la dashboard a 480. Ora sono
  conservati i rettangoli del peer, applicati soltanto al dashboard ancora
  posseduto e corrispondente. Una regressione prova le dimensioni originali
  e rifiuta un peer assente o diverso.
- Un'uscita tardiva dopo una vera transizione di topologia non deve riapplicare
  una snapshot obsoleta. La cancellazione la consuma; errori nel rollback
  nativo nascondono il pannello e richiedono l'arresto del coordinatore.
  Le vere transizioni non riposizionano fisicamente il vecchio peer.
- Un aggiornamento della trascrizione sostituiva tutto il testo read-only
  senza conservare la selezione. Il nuovo percorso usa indici DWORD completi,
  mantiene soltanto una selezione il cui prefisso è invariato e non spezza
  coppie surrogate. Il seguito automatico si sospende quando c'è selezione;
  il viewport viene ripristinato dopo l'eventuale EM_SETSEL. La deduzione
  iniziale era sul sorgente/contratto Win32, non una riproduzione desktop.
- Ogni snapshot di contatori richiamava il layout dei controlli call. Ora
  il percorso testo lo richiede soltanto alla prima applicazione o quando
  cambia Lettura/Controlli. Dimensione, DPI e pulsante esplicito mantengono
  i propri gestori di layout. Non viene attribuito un guadagno RAM/CPU misurato.

## Lettura UI del sorgente

| Before | After | Why |
| --- | --- | --- |
| Eventi vecchi potevano abbreviare la pausa | Termine monotono dell'ultimo armamento | Riduzione prevedibile dopo la nuova interazione |
| Escape conservava misure e dashboard transitorie | Ripristino della snapshot e del peer posseduto | Annullare conserva il layout precedente |
| Nuove frasi sostituivano la selezione | Selezione preservata sul prefisso invariato, seguito sospeso | Permette di leggere e copiare il testo mentre arriva altro parlato |
| Indici potenzialmente oltre 16 bit e a capo misti | DWORD, payload UTF-16 LF/CRLF coerente e limiti | Emoji e testo multilinea non vengono confrontati come byte UTF-8 |
| Contatori e testo rilanciavano il layout call | Placement nei gestori di geometria o cambio modalità | Evita operazioni native senza variazione geometrica |

## Limiti mantenuti

La conservazione della selezione è intenzionalmente prudente: testo sostituito,
cronologia tagliata o lettura nativa oltre il limite non vengono rimappati su
parole forse diverse. Il limite 131072 unità UTF-16 copre i testi call; un
DETAIL della dashboard composto da più sezioni può eccederlo e perdere la
selezione al refresh. Non viene conservata l'orientazione originale di una
selezione fatta da destra verso sinistra. Il payload normalizza LF/CRLF;
i CR isolati restano invariati. Sono limiti del compito, non nuovi errori
presentati come riproduzioni Windows.

Nessuna prova di eventi nativi, cattura schermo, reale selezione/clipboard,
trascinamento/DPI o animazione è stata eseguita. La gestione di audio, ASR,
AI, consenso e affinità della finestra non è stata modificata da questo ciclo.
Nessun benchmark RAM/CPU o riduzione del consumo viene dichiarato.

Riferimenti primari per il percorso testo:
[operazioni EDIT](https://learn.microsoft.com/en-us/windows/win32/controls/edit-controls-text-operations),
[EM_GETSEL](https://learn.microsoft.com/en-us/windows/win32/controls/em-getsel),
[EM_SETSEL](https://learn.microsoft.com/en-us/windows/win32/controls/em-setsel),
[a capo nativi](https://learn.microsoft.com/en-us/windows/win32/controls/em-fmtlines).

## Fonti congelate lette

```text
src/shell.rs  234357ccb7a59190d5f9be63364213c4ddfaf6f06b3dc755b19471beb4410b70
src/assist_overlay.rs  86f3feb73229faaca743ecac1c3347bc2e63d0625d706af7b98272f8b7ba9237
src/assist_text.rs  65c3082c90ad3ecf55ed79ba8b80e522dac743da94b3b92b94facfead966e885
src/main.rs  be4a97a8ce55e4d15d9285665515df09b382cca800adb371560228f3185d21d0
Cargo.toml  c394e7afa5999d49c53be7b25ce6ecd0cd6d0a0ba6aaf2bf4061ffb829d7aa27
Cargo.lock  0f9d8a633403258bf46647e4eb02f1363e7938d7254c0adfa6514d558ad9bfde
```

Conferma del coordinatore: gate finale completato sugli hash sopra riportati, **246 test e build release passati**. Nessuna nuova prova nativa/visuale implicata.
