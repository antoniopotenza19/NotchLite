# Notch compatta e pannello call tra monitor — 0.1.20

Branch `agent/cross-monitor-panel`, base `agent/graphite-floating-panel`.
La richiesta è rendere il pannello call più coerente con la notch e
trascinarlo tra primo e secondo monitor; la notch deve tornare compatta
quando non viene usata. Sorgente: `a9befecc918c39de94af59d388483901a4d35186`.

## Comportamento

- La notch si espande al passaggio del mouse o al clic; dopo l'uscita verifica
  il puntatore reale e si riduce dopo 250 ms. L'apertura dall'eseguibile/tray
  concede 3 s senza interazione; i tasti rinnovano 5 s. Editor, file trascinati e
  `Page::keep_open` conservano le protezioni esistenti. Riuso dei timer e della
  molla grafica, senza nuovo polling/worker.
- Il pannello call si trascina dal titolo anche sul primario, mantenendo
  sessione e HWND. Dashboard e ancoraggio iniziale conservano il secondario.
  Un monitor ricordato assente non viene sostituito automaticamente: una
  nuova scelta esplicita Assistant monitor permette il recupero.
- Posizione relativa DIP ricordata a fine gesto. Ogni finestra gestisce il
  proprio DPI. Aggiornamenti del testo non annullano il movimento; il
  cambiamento DPI prodotto dal gesto aggiorna i font senza revocare la call.
  Cambi veri di topologia o impostazioni conservano Stop e nuova conferma.
- Il doppio clic ripristina l'ancoraggio; un fallimento ripristina anche i
  rettangoli reali e le preferenze, invece dei soli metadati. Se il ripristino
  Windows fallisce, il pannello viene nascosto e il coordinatore arresta.
- Stessa famiglia Segoe UI Variable Text definita nel codice condiviso;
  titolo 15/UI 14/corpo 16/etichette 12 DIP. Palette Graphite esattamente allineata
  a corpo, superficie e bordo della notch. Vetro limitato alla cornice,
  fallback opaco e contrasto elevato conservati.

La fascia superiore dell'intera notch resta riservata anche quando questa
è compatta: evita testo nascosto e salti della call al cambio della capsula.
Per attraversare quel monitor trascina la barra sotto tale fascia. Il
pannello deve entrare nell'area utile: se necessario riducilo prima.

## Verifiche

**237 test passati e release GNU riuscita** su input congelati, locked e
offline. La prima esecuzione aveva 235 passati e un errore in un nuovo test
che pretendeva uguaglianza fisica esatta dopo la quantizzazione DIP 144DPI:
ora controlla la tolleranza massima di 1 px mantenendo dimensioni esatte.
Il gate finale intero è passato dopo il rollback e il recupero monitor.
Avvisi del compilatore preesistenti (dead code/deprecazione) restano visibili.

Le regressioni riguardano selezione esplicita primario/secondario, nessun
ripiego nei vuoti della topologia, movimento con vecchi 630× 1080 px verso
1280× 800 px, posizione indipendente dall'ancoraggio, DPI e reset esplicito
su monitor mancante. I test puri non riproducono gli eventi nativi Windows.
La logica della notch è stata letta attraverso startup, tray, hover, editor,
keyboard e keep_open; tempi e animazione non sono stati osservati.

- [Impronte, build e limiti](VALIDATION.json).
- [Revisione indipendente](REVIEW.md): casi individuati e corretti, nessun
  rilievo concreto aperto nel perimetro letto.
- [Font GDI](FONT-METADATA.json):12 selezioni su DC in memoria, ruoli ai
  DPI 96/144/192, famiglia richiesta selezionata. Nessuna finestra creata;
  nessun confronto della rasterizzazione DirectWrite/GDI.
- [Metadati privacy](PRIVACY-METADATA.json): supporto OS e DWM, nessuna
  applicazione dell'affinità a finestra reale o condivisione provata.
- Graphify AST locale aggiornato:53 sorgenti,2465 nodi,6418 archi, nessuna rete
  o token LLM. La mappa non è una prova degli eventi runtime.

Il binario installato 0.1.19 è stato sostituito dalla 0.1.20 soltanto dopo
la chiusura confermata dall'utente, con backup e SHA 256 verificati.
Impostazioni, profilo Whisper e layout già presenti conservano le stesse
impronte. Non è stata avviata l'interfaccia. Pacchetto separato disponibile
come preview; nessun merge nel main e nessun aggiornamento automatico altrove.

## Limiti

Nessun desktop, screenshot, microfono, audio, call o nuova richiesta AI usati.
Non verificati drag reale tra monitor, eventi/timer Windows, DPI nativo,
resa del vetro/testo, hotkey, condivisione nel client o RAM/CPU di questo layout.
Il trascinamento conserva la richiesta Windows di esclusione dalle catture,
ma non promette invisibilità universale: [limiti](../../SCREEN-PRIVACY.md).
La prova Realtek 0.1.18 è storica e non viene attribuita a questa build.

Direzione già approvata dall'utente. Rifiniture con Unslop di
[Damir Sokolovsky](https://github.com/heydamir/unslop), CC BY 4.0, adattamento
locale APTIOS, ed Emil Design Engineering. [Uso corrente](../../APPEARANCE.md).
