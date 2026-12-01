# Grafite, caratteri e movimento — preview 0.1.21

La notch e il pannello call condividono la famiglia di sistema **Segoe UI
Variable Text** e gli stessi colori Graphite: sfondo `#14171B`, superficie
`#20242B`, testo `#F0F3F6`, bordo `#3B4654`, accento `#ACC6DA`.
La lettura rimane opaca; il vetro DWM interessa la cornice sui sistemi compatibili.

| Ruolo call | Dimensione logica |
| --- | --- |
| Trascrizione e risposta AI | 16 DIP, normale |
| Controlli | 14 DIP, normale |
| Titolo | 15 DIP, semibold |
| Etichette | 12 DIP, semibold |

Il titolo più contenuto e i comandi leggermente più grandi riducono la
differenza rispetto alla notch. La famiglia è definita una sola volta nel
codice per i due percorsi. La notch usa DirectWrite, gli editor nativi GDI:
non viene promessa una rasterizzazione identica. Una prova GDI su DC in
memoria ha confermato il nome del carattere selezionato, senza creare finestre.
Non vengono scaricati font; resta possibile la sostituzione di sistema.

## Notch compatta quando non la usi

La notch si espande al passaggio del mouse o al clic. Quando il puntatore
esce, dopo 250 ms ricontrolla la posizione reale e torna compatta usando la
molla grafica già presente. L'apertura dall'eseguibile o dalla tray concede
3 secondi iniziali; la navigazione da tastiera rinnova una pausa di 5 secondi.
Editor attivo, trascinamento di file e pagine che richiedono di restare aperte
mantengono la protezione esistente. Non viene aggiunto polling del mouse.

## Pannello call fra primo e secondo monitor

Trascina la scritta **Assistente call** nella barra superiore sullo schermo
che preferisci, anche il primario. Il movimento manuale conserva la sessione
ASR/AI e lo stesso HWND, senza ricaricare le impostazioni. Ogni finestra
aggiorna la propria scala per il DPI del monitor.

L'avvio automatico resta sul secondario scelto in **Assistant monitor**;
la dashboard conserva quel monitor. La posizione manuale del pannello call
è ricordata separatamente in `call-panel-position.json`, con identità dello
schermo e offset DIP, scritti a fine gesto. La finestra è limitata all'area
utile, lasciando la fascia della notch. Per entrare in quello schermo, porta
la barra trascinata sotto la fascia riservata alla notch. Se lo schermo ricordato scompare,
non viene scelto automaticamente un altro display: una nuova scelta in
**Assistant monitor** ripristina esplicitamente l’ancoraggio. Cambi reali della
configurazione schermi e delle impostazioni interrompono l'ascolto e
richiedono una nuova conferma.

Il **doppio clic sul titolo** riporta il pannello all'ancoraggio sul
secondario assegnato. Se il ripristino non entra, conserva il layout con
un avviso. **Ingrandisci/Compatto** e i bordi di ridimensionamento restano
utilizzabili. Le dimensioni usano `call-panel-size.json`; **Non salvato**
consente di ritentare il salvataggio dal pulsante.

La 0.1.21 conserva le attese della notch anche quando Windows consegna un
vecchio evento timer dopo la riapertura. **Esc** durante uno spostamento o
ridimensionamento ripristina preferenze e pannelli del gesto annullato.

## Leggere e copiare il testo live

Seleziona il testo come in un normale editor. Nuove parole conservano la
selezione quando il prefisso resta invariato; la coda non viene seguita
mentre selezioni. Una sostituzione o rimozione di quella parte della
cronologia cancella la selezione, per evitare di copiare parole diverse.
Le posizioni rispettano UTF-16, emoji e ritorni a capo Windows. La sola
visualizzazione usa CRLF; il testo originale e gli export non sono riscritti.
Aggiornamenti testuali o dei contatori non riposizionano tutti i controlli:
la geometria viene gestita da dimensioni, DPI e passaggio Lettura/Controlli.

## Vetro e protezione

DWM richiede Graphite, Windows 11 build 22621+, composizione e trasparenza
attive, contrasto elevato disattivato e risparmio energetico spento.
Negli altri casi si usa il fondo opaco e si ripristinano gli attributi DWM
di sistema. Il testo mantiene contrasto AA sulle superfici effettive.

La richiesta Windows di esclusione dalle catture rimane applicata alla
finestra; spostarla non rimuove l'affinità. Una condivisione reale dipende
anche dal client: [comportamento e limiti](SCREEN-PRIVACY.md).

## Verifiche e limiti

[Registro corrente](loops/polish22/STATUS.md): test, compilazione e review
indipendente. La verifica del font su DC in memoria resta nel
[registro precedente](loops/float21/FONT-METADATA.json). Non sono stati usati desktop,
screenshot, call reali o microfono. Movimento reale, temporizzazione Windows,
resa visiva, DPI nativo e condivisione devono ancora essere osservati.
Nessun nuovo benchmark RAM/CPU accompagna questa modifica.

Direzione già scelta dall'utente, rifinita con la guida Unslop di
[Damir Sokolovsky](https://github.com/heydamir/unslop), CC BY4.0, adattamento
locale APTIOS, ed Emil Design Engineering. [Tipografia Windows](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography).
