# Revisione indipendente — sorgente alternativa Teams

Stato: revisione statica chiusa sul freeze della preview **0.1.17**, base
`7aba5e7`. Nessun rilievo concreto aperto nel perimetro letto. Il problema
Teams originario non è stato riprodotto e non viene dichiarato risolto.

## Cosa cambia

Una seconda scelta esplicita permette di acquisire l’albero di un antenato
Teams verificato, oltre al processo proprietario esatto già disponibile.
La proposta predefinita resta esatta. Nuovi livelli e contatori mostrano
la differenza fra metadati della sessione e PCM acquisito, con una copia
numerica mantenuta in memoria dopo Stop. Non cambiano modello ASR o AI.

Metodo: AGENTS e Ponytail Review del repository, con checklist originale.
Il revisore ha modificato soltanto questo rapporto. Nessuna produzione,
indice Git, build, audio, desktop o chiamata al provider avviati da questo
agente. Le prove dell’integratore restano registrate separatamente.

## Controlli completati

- **Consenso e identità.** Catalogo e chiavi distinguono target esatto e
  albero. La deduplica include la coppia root PID/creazione, il livello
  istantaneo non cambia l’identità. suggested esclude gli alberi anche
  dopo Ignora dell’esatto; la variante più ampia richiede la selezione
  e la successiva conferma. Le opzioni aggiuntive non espellono gli
  esatti dal limite del catalogo.
- **Antenati verificati.** La catena è limitata a otto passaggi, rileva
  cicli e confronta i tempi di creazione. Attraversa soltanto Teams o
  WebView2; i processi Teams devono avere lo stesso percorso eseguibile.
  Conserva soltanto il prefisso fino all’ultimo Teams verificato, senza
  includere il launcher estraneo. Un launcher sopra quel prefisso non
  più accessibile o con PID riusato viene escluso. Senza un antenato
  Teams distinto verificato non viene offerta una variante identica.
- **Vita e revoca.** I processi nella catena hanno handle mantenuti e
  devono restare vivi. Il target conserva PID/creazione del proprietario
  della sessione, separati dal root. selected_live ricostruisce la stessa
  variante; Capture mantiene e controlla sia proprietario sia root.
  Cambio proprietario, fine sessione o perdita della catena interrompono
  la cattura. Non si passa automaticamente a un fratello, un altro root,
  un microfono o il mix globale.
- **Telemetria limitata.** Il meter usa GetPeakValue in lettura, una volta
  per refresh, non nel percorso di verifica da circa 20 ms. Dati non
  finiti restano non disponibili, i valori validi sono limitati alla
  scala indicata. I massimi sono dal consenso; la UI distingue livello
  di sessione campionato e picco PCM, ultimo pacchetto e flag Windows.
  Non identifica la voce e non garantisce che una lettura bassa significhi
  assenza di parlato. Stop azzera lo stato del monitor; l’assistente
  conserva solo numeri/PID in memoria, senza parole o titolo della call.
- **CLI e budget.** La diagnostica conta separatamente sessioni esatte e
  opzioni di albero, evitando di presentare due varianti come due nuove
  sessioni native. Il percorso diagnostico resta metadata-only e non
  chiama confirm. Le code PCM, le attivazioni pendenti, i target e gli
  handle della catena restano limitati. Non sono aggiunti timer, thread
  o dipendenze esterne per queste letture.
- **Verifiche scritte.** Letti i test di chiavi separate, Ignora senza
  proposta più ampia, cambio root/creazione, picchi che non riassociano
  il target, priorità degli esatti al limite, catene estranee/mancanti/
  riusate/cicliche/profonde, handle non più vivi, valori meter non validi,
  flag silenzio e conservazione della sola diagnostica dopo Stop. Sono
  test del sorgente e dei limiti puri; il revisore non li ha eseguiti.

Le osservazioni preliminari di review sono state recepite prima del
freeze: esclusione root da suggested, conteggi CLI distinti e rimozione
della lettura meter ripetuta nel controllo frequente. Non sono correzioni
dimostrate del silenzio Teams riportato dall’utente.

## Perimetro e limiti della prova reale

La chiamata è terminata: mancano misure sincronizzate durante voce davvero
udibile. Il nuovo scope è Teams e il suo albero di processi/figli; può
includere altri contenuti riprodotti dai figli e non isola una persona.

Due sessioni con lo stesso PID e lo stesso root possono mostrare righe
uguali: il filtro audio applicato è identico, mentre ciascuna variante
rimane legata alla session_id che l’ha originata e si ferma se essa finisce.
La prova utile confronta processo esatto e antenato distinto, non due
righe duplicate dello stesso filtro. Questo limite va conservato nella
guida della preview.

Non verificati dal revisore: build/test eseguiti, cattura live Teams o
Discord, confronto PCM/sessione nella stessa voce, resa/interazione dei
controlli Win32, hotkey, condivisione schermo o consumo RAM/CPU. Il diverso
formato del sample Microsoft non è stato dimostrato causa del guasto e non
è stato cambiato da questa patch.

## Snapshot letto

Le impronte identificano i byte congelati, non una certificazione del
runtime. Un cambiamento successivo richiede confronto del delta.

| File | SHA-256 |
| --- | --- |
| `src/call_audio.rs` | `bb8cfab85ba659e925ce016e69fd2dbb0e45cd389e451b16b26a18e716537544` |
| `src/call_audio/capture.rs` | `61bd8f38aca28b3ab1d674eb0609f7b9b5232286db9eec22796bc487a4f303aa` |
| `src/call_audio/windows.rs` | `0402ada05d85f1282a5a9138c094b073bf93445ef372dd5f25c7c1b582f687fa` |
| `src/assist.rs` | `618ff7bf2272078220e85933ead11c75a8da7ee2ebbe2e06e9b4239c6ad2be5a` |
| `src/assist_overlay.rs` | `d97c036010304a21d4633eac4eef8422aa15d2a213691d3ee3cdee2c661a018f` |
| `src/call_session.rs` | `2474875d2e8fab994e26a05358b05c69f8bfa961fbea8d0abcd77afc44ffd603` |
| `Cargo.toml` | `4eec8165ef4898604e74cbc12d97880f89bd360ddb2f8b6f1bf3a21c911c2b6f` |
| `Cargo.lock` | `b7547f6c2dfde50d79d5ff32cf742783c6d89faca6edcc68497a0e23475ed536` |

Verdetto statico: nessun rilievo concreto aperto; idoneo al gate di
integrazione e alla successiva prova esplicita della preview. Non equivale
a «Teams risolto». Tenere aperta la verifica con interlocutore udibile.
