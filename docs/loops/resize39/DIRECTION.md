# Iterazione 39 — Ridimensionamento diretto del foglio grafite

## Incarico e limite delle prove

Revisione Motion/UX del solo Assistente call, senza desktop, audio, AI o esecuzione dell'app. Ho ispezionato i cinque PNG nativi già prodotti in `iteration-38/native-final`: `controls.png`, `response.png`, `response-resize-0.png`, `response-resize-1.png`, `response-resize-2.png`. Ho letto `assist_layout.rs`, `assist_overlay/shell.rs`, i percorsi `layout_controls_inner`, `refresh_call_frame`, `resize_call` e `WM_SIZE` in `assist_overlay.rs`, e il trattamento dei lettori in `native_rich.rs`.

Questi fotogrammi dimostrano composizione e testo visibile alle dimensioni catturate. Non dimostrano durata dei frame, assenza di flash fra i frame, fluidità sotto carico o assenza della cornice sul compositor del desktop. I tre fotogrammi resize usano una risposta sintetica diversa da `response.png`: tale differenza di contenuto non è un difetto di conservazione dei dati.

## Direzione in cinque righe

- **Prodotto:** seguire la domanda in corso e leggere una risposta mentre continua la call.
- **Carattere:** preciso, quieto, immediato.
- **Materia:** un foglio di lettura grafite con strumenti subordinati.
- **Enfasi:** testo della risposta e reale stato di ascolto, senza effetti sulla cornice.
- **Firma:** la capsula segue la mano; contenuto, selezione e Stop restano utilizzabili.

## Due alternative confrontate

### A — Manipolazione diretta, scelta

Il bordo trascinato segue subito la posizione del puntatore, con l'ancora opposta ferma. Regione e geometria dei figli vanno coordinate prima della richiesta di ridisegno completo alla dimensione corrente. Questo ordine non garantisce un aggiornamento atomico del compositor. Nessuna interpolazione dopo il rilascio, nessuna traslazione del testo o dissolvenza delle azioni. La qualità viene dalla continuità del contenuto e dalla corrispondenza fra gesto e dimensione.

È coerente con i vincoli del progetto e conserva la selezione nativa. La medesima risposta immediata è adatta anche a chi riduce il movimento: il cambiamento geometrico richiesto dal puntatore rimane, mentre non si aggiunge movimento ornamentale.

### B — Inerzia o easing decorativo, scartata

Interpolare dimensioni, scala o opacità della capsula durante o dopo il gesto potrebbe sembrare più morbido in una presentazione. Qui separerebbe puntatore e bordo, prolungherebbe il reflow del testo e aggiungerebbe stati intermedi da interrompere su Escape, Stop, perdita della cattura o cambio DPI. Non risolve il difetto leggibile nel frame minimo. Non introdurre timer globale, loop di animazione, dipendenze o screenshot del contenuto come surrogato del RichEdit nativo.

## Osservazioni dai PNG e conseguenze

1. **Il lettore conserva una gerarchia coerente ai tre formati.** Risposta in alto, trascrizione sotto il separatore, Stop in basso a sinistra e Rispondi a destra. Nel frame ampio compare spazio libero sostanziale fra la risposta breve e la trascrizione. È spazio di lettura utile per risposte più lunghe, non un motivo per centrare o animare il testo.
2. **Il minimo mostra una riga di risposta tagliata verticalmente.** In `response-resize-1.png` dopo `std::make_unique<int>(42);` si vedono soltanto le parti superiori della riga successiva, appena sopra la separazione. Non affermo perdita del testo: il corpo resta un lettore nativo scorrevole. Il taglio, però, fa apparire il ridimensionamento incompleto. La trascrizione dispone già nel sorgente di una rettifica del viewport a righe complete; la risposta non ha lo stesso trattamento.
3. **La testata cambia composizione alle soglie responsive.** Il titolo è presente nel frame largo e assente a 300 DIP; stato, lingua e azioni rimangono. Questo è un comportamento adattivo intenzionale, non una ragione per aggiungere una transizione. Le soglie 420/500 DIP richiedono soprattutto stabilità e assenza di sovrapposizioni al passaggio in entrambe le direzioni.
4. **Il segno della presa resta subordinato.** Nei PNG sono visibili piccoli tratti nell'angolo inferiore destro, senza bordo continuo intorno al foglio. Il sorgente offre una zona interna di 24 DIP al corner e bordi di 6 DIP: non serve un contorno più evidente per rendere il gesto praticabile. L'area operativa deve restare fuori da Rispondi e dentro la regione arrotondata.
5. **Controls non necessita una nuova composizione.** Etichette Sorgente audio e Lingua allineate, campi a piena superficie grafite, footer con una sola azione forte. Non introdurre un'animazione di espansione dei singoli campi o mutare questa gerarchia per dimostrare un miglioramento.

## Quattro interventi o vincoli operativi per il coordinatore

1. **Consolidare il percorso di ridisegno già corretto.** Il sorgente corrente applica regione, posiziona i figli con ridisegno differito e richiede un `RedrawWindow` finale con tutti i figli. Durante lo staging invia però ancora `SetWindowText` e `EM_SETRECT`: il percorso non costituisce una transazione atomica dei controlli o del compositor. Conservare il coordinamento regione/layout/richiesta finale e ridurre le mutazioni ridondanti misurate. Evitare ricalcoli o ridisegni per rettangoli invariati, senza accodare una dimensione vecchia al rilascio. Una superficie visivamente coerente è il risultato desiderato; atomicità del compositor e frequenza dei frame non sono provate.
2. **Correggere il viewport della risposta al minimo, se confermato dal test nativo.** Usare l'avanzamento effettivo della risposta, oggi 24 DIP, e i metrici nativi per mostrare righe complete invece della fascia di glifi tagliata. Non cambiare font, dimensione minima, divisione risposta/trascrizione o testo raw. Non applicare un arrotondamento cieco che ritagli la parte alta di una riga dopo uno scroll: controllare origine e ultima riga visibile. Preservare selezione, posizione di lettura volontaria e possibilità di raggiungere l'intero testo.
3. **Mantenere corrispondenza gesto/geometria e cancellazione.** Nessun easing durante il trascinamento; nessuna animazione al rilascio. La nuova presa deve essere possibile subito dopo la precedente. Escape/perdita cattura/chiusura revocano il gesto; il commit non deve essere confuso con un rollback da `WM_CAPTURECHANGED`. Il cambio DPI non deve ricondurre la finestra alle dimensioni precedenti al movimento successivo.
4. **Lasciare immutati gli elementi che orientano.** Raggio28, palette approvata, font18/17 del lettore, baseline testata28, posizioni relative delle azioni. Stop sempre disponibile nei contesti attivi, focus nativo visibile senza cornice rigida. Nessun caricamento finto, impulso del pallino, hover scale o apparizione ritardata di Rispondi.

## Ricerca locale e criterio adottato

Caricate le istruzioni canoniche Design Team, il ruolo `design-motion`, `references/ui-polish.md`, l'adattamento UI UX Pro Max e Unslop, il metodo upstream Unslop e i segnali pertinenti. Unslop: Damir Sokolovsky / heydamir, CC BY 4.0; la revisione conserva l'identità grafite e le funzionalità approvate.

Query locale eseguita prima della scelta:

```text
python -B D:/IndustrialOS/industrial-suite/skills/design-team/vendor/nextlevelbuilder/ui-ux-pro-max/scripts/search.py
  "direct manipulation dragging resize motion feedback reduced motion" --domain ux -n 3 --json
```

Risultati: `Animation / Reduced Motion` (High), `Animation / Excessive Motion` (High), `Maps / Map Camera Reduced Motion` (Medium). I primi due sostengono l'assenza di animazione non necessaria; il terzo è specifico delle mappe e non viene trasferito alla finestra Win32. Le indicazioni CSS del catalogo non sono API native da copiare. Il principio pertinente di `ui-polish.md` è dare riscontro immediato all'input e trattare inversione e input ripetuto; nessuna durata è universale. La fonte principale per la scelta resta il task di lettura durante una call e il comportamento del codice esistente.

## Verifica proposta, eseguita dal coordinatore

- Sequenza propria di finestre nascoste: grande → 300×320 → intermedio → grande, poi inversione rapida e ripetizione del medesimo rettangolo. Controllare ancora fisica, regione e geometria reale dei figli a ogni passo, senza cambiare impostazioni o preferenze dell'utente.
- Caso di contenuto nuovo: risposta con Unicode e identificatori C++, una selezione attiva e scroll volontario a metà; ridurre, espandere e aprire/chiudere Controls. Raw completo e selezione devono sopravvivere; il gesto non deve sostituire il contenuto o imporre il fondo.
- Caso di leggibilità nuovo: risposta sintetica a righe sufficienti per oltrepassare il bordo inferiore al minimo. Registrare viewport e posizioni native dei caratteri per confermare che l'ultima riga resa non sia una striscia di glifi; tutto il testo deve restare raggiungibile con lo scroll.
- Conservare Stop visibile e attivo nel busy, focus riconoscibile, lock dei campi durante ascolto; Controls min520×440 e reader min300×320. Verificare anche soglie419/420 e499/500 DIP con DPI frazionari.
- L'alpha fuori regione dei PNG e i getter degli stili possono escludere errori del fixture. Non usarli per affermare assenza di alone del compositor reale o fluidità temporale. Se non si misura una sequenza temporale, riferire soltanto correttezza dei passi geometrici.

## Consegna

Questa nota è l'unico file di mia competenza nell'iterazione39. Nessuna modifica di prodotto, build, nuova esecuzione nativa, acquisizione desktop, chiamata audio o richiesta AI effettuata. Il coordinatore sceglie l'implementazione e conduce le prove; il verificatore indipendente mantiene separata la valutazione del caso nuovo.

