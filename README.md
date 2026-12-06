# NotchLite

**Preview 0.1.36:** Controlli e lettore condividono la superficie grafite: valori a 16 DIP, campi morbidi senza cornici annidate e una sola conferma primaria. Conservati shell senza cornice, consenso, Stop e testo completo. [Confronto e verifiche](docs/loops/premium36/STATUS.md).

**Preview 0.1.35:** guscio call ricostruito senza lo stile di cornice ridimensionabile nel grafite normale. Trascinamento e resize sono gestiti dal pannello; Esc e annullamento ripristinano posizione e preferenze. Corretto anche il passaggio a Controlli durante un gesto. [Prove native e limiti del compositore](docs/loops/shell35/STATUS.md).

**Preview 0.1.34:** cornice DWM disabilitata nel grafite normale, focus sottolineato e angoli realmente trasparenti nelle anteprime. Il controllo precedente ignorava i pixel esterni alla regione arrotondata: ora BMP e PNG sono verificati anche lì. [Risultato e limiti](docs/loops/border34/STATUS.md).

**Preview 0.1.33:** lettore call ridisegnato su riferimenti Mobbin: risposta sulla superficie grafite, metadati senza badge pieno e footer compatto. Corretti titolo della domanda espansa e righe della trascrizione alla misura minima. [Render, riferimenti e verifiche](docs/loops/reader33/STATUS.md).

**Preview 0.1.32:** eliminato il contorno esterno grafite; ricomposizione più conservativa dei segmenti; preparazione AI riutilizzata per le richieste successive nella stessa chiamata, su azione esplicita e per massimo 60 secondi. [Prove, tempi e limiti](docs/loops/precision32/STATUS.md).

**Preview 0.1.31:** risposta in primo piano e domanda riletta espandibile nel pannello grafite; azioni native **Call / Coding / Focus**; glossario Whisper facoltativo e temporaneo. Aggiunto un [banco prova finito](benchmarks/loop34/README.md) con fixture fissate, confronto baseline/glossario e AI solo su richiesta esplicita, massimo 3 invii utili. [Uso corrente](docs/TRY-IT.md).

**Preview 0.1.24:** pannello call riprogettato nella forma approvata 560×360DIP, con sagoma arrotondata reale, superficie grafite unica e soli **Rispondi/Stop** nella lettura. Rimossi Riassumi, Esporta e traduzioni. Priorità alla cattura prima del catalogo, buffer render richiesto 200 ms e normalizzazione limitata per ingressi deboli. **256 test e release passati**; copia installata aggiornata con backup, senza aprire il desktop. [Uso corrente](docs/TRY-IT.md), [prove e limiti](docs/loops/capsule23/STATUS.md), [concept approvato](docs/design/call-capsule23/approved-concept.png).

I blocchi seguenti conservano i precedenti cicli di sviluppo.

**Preview 0.1.21:** corretti eventi obsoleti del timer di riduzione e annullamento dei gesti del pannello call, compresa la dashboard collegata. La selezione del testo live resta quando il prefisso non cambia; nuovi segmenti non forzano lo scorrimento mentre selezioni. Layout nativo aggiornato solo quando serve alla geometria. **246 test e build release passati**, revisione indipendente; copia installata aggiornata con backup, senza avviare GUI. [Registro e limiti](docs/loops/polish22/STATUS.md).

**Preview 0.1.20:** la notch torna compatta quando esce il mouse e si espande al passaggio o al clic; editor e trascinamento restano protetti. Il pannello call si trascina dal titolo anche fra primo e secondo monitor, ricordando la scelta. Caratteri e colori Graphite condivisi, titolo più discreto, corpo16DIP. **237 test e release passati**; movimento, tempi Windows e resa visiva restano da verificare senza usare il desktop. [Uso e aspetto](docs/APPEARANCE.md), [verifiche](docs/loops/float21/STATUS.md).

NotchLite è una versione derivata di [Ada Notch](https://github.com/Yemresalcan/ada-notch), con un profilo essenziale e correzioni di affidabilità e validazione. Gran parte del codice resta quello originale: non è una riscrittura integrale. Nome e identità grafica sono provvisori.

Obiettivo: realizzare gradualmente una notch Windows semplice e leggera, prendendo le funzioni pubblicamente descritte da NotchPixel come riferimento. [Build portatili](https://github.com/antoniopotenza19/NotchLite/actions) oppure leggi [le istruzioni](docs/TRY-IT.md).

## Stato reale

La preview di questo branch è **0.1.19**: la trascrizione prosegue mentre scegli quando chiedere una risposta. **Trascrivi + AI** abilita il permesso; **Rispondi** o **Ctrl+Caps Lock** invia la domanda accumulata dopo averne completato la trascrizione. Nessun worker AI, server o invio viene avviato dal percorso call prima di quel comando. Le nuove frasi restano per la richiesta successiva, anche durante la generazione. [Uso](docs/CALL-ASSISTANT.md), [call C++ in inglese](docs/CPP-CALL.md), [stato della 0.1.19](docs/loops/glass20/STATUS.md), [verifiche storiche 0.1.16](docs/loops/manual17/STATUS.md). La scelta EN e il modello Turbo configurato restano invariati; il [confronto ASR precedente](docs/loops/cpp16/STATUS.md) è un record distinto.

**Pannello grafite mobile 0.1.19:** font di sistema **Segoe UI Variable Text**, corpo di lettura 16 DIP e ruoli distinti per titolo, controlli ed etichette; cornice vetro DWM nativa, editor opachi e fallback rispettoso di contrasto elevato, trasparenza e risparmio energetico. Trascina il titolo **Assistente call** per muoverlo entro l’Assistant monitor assegnato sotto la notch, mantenendo trascrizione e AI attive; la posizione è salvata a fine gesto in un file separato. Doppio clic sul titolo ripristina l’ancoraggio quando lo spazio lo consente. La finestra separata mantiene la richiesta di esclusione dalle catture; una condivisione reale resta da verificare nel client usato. Nessun nuovo timer, font scaricato o benchmark RAM. [Aspetto e uso](docs/APPEARANCE.md), [protezione della finestra](docs/SCREEN-PRIVACY.md), [233 test locali e limiti](docs/loops/glass20/STATUS.md).

**Uscita audio 0.1.18:** nel pannello Call assistant apri **Controlli**, scegli **Uscita audio · nome dispositivo** e conferma **Trascrivi** oppure **Trascrivi + AI**. Puoi scegliere cuffie o altoparlanti anche senza una sessione Teams attiva. Questa modalità acquisisce il mix di **tutte le app riprodotte su quell'uscita**, escludendo il microfono; può comprendere notifiche, altre schede, un tuo audio riprodotto o un'eco remota. I marcatori **predefinita/comunicazioni** sono informazioni, non una scelta automatica. Il dispositivo resta quello identificato al consenso: un cambio dell'uscita predefinita non lo sostituisce e la rimozione interrompe l'ascolto. Nessun ripiego automatico da un processo all'uscita, nessuna modifica al routing audio di Windows. [Uso e prova dei livelli](docs/TEAMS-DIAGNOSTICS.md), [verifiche della 0.1.18](docs/loops/output19/STATUS.md). Il coordinatore ha completato una prova reale di 12 secondi sull'uscita scelta dall'utente: sono arrivati pacchetti PCM con segnale sopra il silenzio digitale, senza salvare audio, aprire il microfono o invocare ASR/AI. Questa prova non collauda cuffie, call Teams o accuratezza della trascrizione. [Contatori della prova](docs/loops/output19/OUTPUT-LEVEL.json).

**Teams 0.1.17:** se senti l'altra persona ma la sorgente esatta rimane silenziosa, premi Stop e scegli esplicitamente **Microsoft Teams · intera app**, quando disponibile, poi conferma **Trascrivi** per verificare prima l'arrivo del testo. La nuova sorgente include un antenato Teams verificato e i suoi figli; può comprendere altri contenuti riprodotti dai figli. La scelta esatta resta predefinita e non viene allargata automaticamente. Controlli distingue picchi della sessione e PCM, conteggio pacchetti e flag di silenzio Windows, conservando la diagnosi numerica in memoria dopo Stop. La causa della call segnalata resta da dimostrare; nessuna nuova cattura reale o prova desktop è implicata. [Procedura e limiti](docs/TEAMS-DIAGNOSTICS.md).

Il precedente ciclo di integrazione **0.1.14** per Windows x64 Rust ha aggiunto un ciclo di sviluppo su branch separati per trascrizione, rapidità AI e strumenti testuali. [Registro e verifiche](docs/loops/STATUS.md), [organizzazione dei loop](docs/loops/README.md). Il precedente aggiornamento locale alla 0.1.17 è registrato nel [ciclo Teams](docs/loops/teams18/STATUS.md). L’aggiornamento locale alla 0.1.18 resta nel [registro precedente](docs/loops/output19/STATUS.md). La copia chiusa su questo PC è stata successivamente aggiornata alla **0.1.19** con backup e hash verificati, conservando impostazioni, profilo Whisper e file di layout già presenti, senza avviare la GUI. Questa operazione locale non aggiorna gli altri PC; [verifiche correnti](docs/loops/glass20/STATUS.md). Le companion telefono della 0.1.6 restano distinte: [build precedenti](docs/review/iteration-6/CI.json).

**Collegamento alle chat:** verificato su un server Codex locale condiviso con accesso ChatGPT: due client hanno osservato la stessa chat, risposta, completamento e token. Nel pannello, **Nuova chat** crea una sessione in sola lettura nella cartella scelta; **Send** invia esplicitamente il messaggio. **Avvia server locale** richiama il gestore ufficiale, senza fermarlo quando il pannello si chiude. [Preparazione del server](docs/CODEX-SHARED-SERVER.md). Le chat già aperte nel server incorporato di Codex Desktop **restano separate**: non sono migrate o controllate da questo collegamento.

**Monitor:** **Settings > Notch monitor** sceglie lo schermo della notch; **Assistant monitor** sceglie il secondario dei pannelli. I pannelli riservano la fascia della notch aperta, evitando la sovrapposizione sul monitor verticale. [Comportamento](docs/MONITORS.md).

**Pannello call 0.1.13:** Lettura mostra trascrizione e risposta AI; **Controlli** apre sorgente, contesto e consenso. Cornice glass DWM opzionale, testo su grafite opaca e Stop visibile. Errori del monitor e audio assente/silenzioso sono leggibili; cambio proprietario Teams richiede nuova conferma. La call segnalata non è stata riprodotta. [Uso e diagnosi Teams](docs/TEAMS-DIAGNOSTICS.md), [ricerca chat esterne Claude/Codex](docs/research/EXTERNAL-CHAT-OPTIONS.md).

**Trascrizione 0.1.12:** Small CPU o Turbo Vulkan opzionali, italiano e VAD. Sul campione pubblico italiano Turbo ha ridotto le modifiche di parola da 39/159 a 6/159 rispetto a Base; non è un collaudo Discord. Il profilo ASR e il modello AI effettivo sono visibili nel pannello. Runtime separati con hash fissati, GPU esplicita e senza ripiego CPU nascosto. [Confronto e risorse](docs/review/iteration-13/TRANSCRIPTION.md).

**Call, storico 0.1.10:** dopo il rilevamento si sceglieva **Trascrivi** oppure **Trascrivi + AI**. La 0.1.10 corregge il segmento di sola sovrapposizione/silenzio, usa il profilo locale Base con contesto completo e rilevamento voce, e aggiunge suggerimenti automatici sul server Codex condiviso con l'accesso ChatGPT. Lo stato mostra preparazione, richieste ed errori; Stop interrompe audio e richieste AI. I campionamenti del testo non eseguono strumenti. Sono stati verificati file sintetici, non l'accuratezza della tua call Discord. [Uso e limiti](docs/CALL-ASSISTANT.md), [motore locale](docs/CALL-TRANSCRIPTION.md), [AI su comando e diagnostiche legacy](docs/CALL-LIVE.md). Il vecchio invio automatico è stato sostituito dal flusso esplicito della 0.1.16.

Il doppio clic apre il pannello; rilanciare l'app riapre l'istanza esistente. **Tray only**, attivo di default, lo mantiene senza pulsante in taskbar/Alt+Tab: puoi riaprirlo dall'icona della tray. **Exclude from capture**, anch'esso attivo di default, richiede a Windows di escludere le finestre proprie dalle catture compatibili. Le opzioni sono in Settings e nel menu tray. Non basta nascondere il pulsante per escludere il contenuto da una condivisione; controlla l'anteprima della tua app di call. [Funzionamento, recupero in caso di errore e limiti](docs/SCREEN-PRIVACY.md). Escape torna alla capsula. Apertura e navigazione furono osservate nella 0.1.2; la dashboard condivisa conserva la verifica con due client della 0.1.7 e il ponte call quella della 0.1.8. La 0.1.10 ha test di codice e diagnostiche su audio sintetico e server AI: GUI, focus e condivisione reale restano da collaudare. Nessuna automazione del desktop.

**Grafite e pannello call (0.1.11):** palette opaca, accento azzurro tenue, selezione più chiara e pulsanti call nativi coordinati. **Ingrandisci/Compatto** e i bordi sinistro/inferiore ridimensionano il pannello entro lo schermo; la misura viene salvata in DIP separatamente dai moduli, senza ricaricarli durante il resize. [Aspetto e uso](docs/APPEARANCE.md).

**Aspetto della notch:** quattro preset in Settings > Appearance: Original, Graphite, Midnight e Rose. La nuova barra a icone rende direttamente selezionabili le pagine abilitate; nome della sezione leggibile sotto il contenuto e Ctrl+Tab/Ctrl+Shift+Tab fuori dagli editor. Il riferimento visivo è Noci Share, con implementazione e risorse del nostro fork. [Navigazione e schema offline](docs/MODERN-NAVIGATION.md), [palette](docs/APPEARANCE.md), [revisione](docs/review/iteration-5/REVIEW.md).

**Telefono (preview 0.1.6):** [QR e scambio file sulla LAN](docs/PHONE-SHARE.md) con [companion Android e iPhone](docs/COMPANION.md), certificato verificato dal QR e consenso sul PC. Settings > Phone link (LAN) è spento anche nei profili esistenti; il server parte soltanto con Start QR pairing. Sessioni temporanee, un file per direzione, massimo 256 MiB. Nessun tunnel o cloud. Bluetooth è un incremento successivo, non ancora attivabile. Restano da provare GUI e telefoni reali; su iPhone serve una build firmata.

**Orologio indipendente:** la 0.1.4 aggiunge Settings > Desktop clock, disattivato di default. Usa una finestra GDI, il timer già presente e i colori del preset. Ora 24 ore e data locale, posizione fissa sul monitor principale; si mostra solo quando il desktop è attivo e lascia passare i clic. Non è ancora un widget ancorato dietro le icone. [Comportamento e limiti](docs/DESKTOP-CLOCK.md), [revisione del modulo](docs/review/iteration-4/REVIEW.md).

La [misura RAM della 0.1.2](docs/PERFORMANCE-0.1.2.md) resta storica. La misura della 0.1.11 riguarda soltanto il profilo UI inattivo descritto in PERFORMANCE.md; non una trascrizione o una call AI attiva. I contatori della nuova dashboard campionano i processi quando viene abilitata: non rappresentano un benchmark già eseguito o un'attribuzione RAM a ciascuna chat.

**Obiettivo visivo:** personalizzare anche il desktop nel suo insieme. Il primo orologio è un modulo sperimentale da collaudare; barra/dock, sfondo coordinato, vetro e altri widget sono ancora da implementare. Vedi [esperienza desktop completa](docs/DESKTOP-EXPERIENCE.md).

Le funzioni ereditate sono codice presente nella base, non funzionalità certificate sul tuo PC. Vedi [ROADMAP.md](docs/ROADMAP.md) per le parti mancanti.

## Modifiche iniziali

- Eseguibile previsto: `notchlite.exe`; identità della finestra, mutex, voce di avvio e cartelle dati separati da Ada.
- Primo avvio: notch minimale, preset Graphite, senza mascotte; attivi soltanto deposito file, lista attività e timer focus. Le configurazioni esistenti sono conservate.
- Gli altri moduli già presenti restano attivabili in Settings. I moduli disattivati non vengono costruiti all'avvio.
- Il profilo iniziale viene scritto solo se manca il file delle impostazioni. Le scelte successive vengono conservate.
- Il timer da 500 ms della mascotte viene attivato solo quando la mascotte è abilitata.
- Intervallo richiesto delle transizioni portato da 1 a 16 ms; non è una misura della frequenza effettiva.
- Restano il controllo generale ogni secondo e, quando si abilita la musica, i worker e le animazioni media ereditati. Il programma non promette CPU zero.
- Logo e risorse grafiche provengono ancora da Ada e dai componenti indicati in NOTICE; la nuova identità grafica è da realizzare.

Nella 0.1.2: scrittura iniziale del profilo senza file finali parziali o sovrascritture, sospensione del rendering quando la capsula è nascosta dal fullscreen, apertura esplicita e incolla testuale limitato nei campi.

## Team di sviluppo

[AGENTS.md](AGENTS.md) collega il [team](team/DEVELOPMENT.md), le skill locali Ponytail e lo script [Update-CodeGraph.ps1](tools/Update-CodeGraph.ps1). Graphify genera una mappa AST locale dei sorgenti; Ponytail guida implementazione e review. Sono strumenti di sviluppo, senza nuove dipendenze nel processo dell'app.

## Compilazione

Per usare il pacchetto portatile non serve installare Rust. Per ricompilare: Windows x64, Rust e compilatore C per ring; toolchain MSVC con Windows SDK oppure GNU con MinGW completo. Le toolchain della sessione restano nella cartella di lavoro. Non è richiesto un browser incorporato per la UI. Le licenze delle dipendenze Rust sono in [licenses/rust](licenses/rust/README.md).

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\notchlite.exe
```

Il comando finale avvia manualmente l'app. Nessun avvio automatico è stato impostato durante la preparazione.

Dati del fork:
- `%APPDATA%\NotchLite\settings.txt`: impostazioni.
- `%APPDATA%\NotchLite`: liste e calendario.
- `%LOCALAPPDATA%\NotchLite`: cache e deposito file.

Il doppio clic apre il pannello e lo mantiene visibile; Escape torna alla capsula (durante una modifica, prima chiude l'editor). In modalità capsula, passare il mouse per aprirla e allontanarlo per richiuderla. Settings è l'ultima pagina. Clic destro sulla notch o sull'icona nell'area di notifica per aprire il menu con Exit.

Abilitando musica, meteo o calcio si abilitano anche le richieste di rete del codice ereditato: rispettivamente testi delle canzoni, previsioni/geolocalizzazione e risultati sportivi. Il profilo iniziale li lascia spenti. L'opzione avvio con Windows resta una scelta manuale.

## Misurazione

Aprire l'app compilata, lasciarla stabilizzare e trovare l'ID del processo:

```powershell
Get-Process notchlite | Select-Object Id
.\tools\Measure-Notch.ps1 -TargetProcessId 1234 -Label idle -OutputDirectory .\measurements
```

Sostituire 1234 con l'ID effettivo. Lo script osserva soltanto il processo indicato; non lo avvia e non lo chiude. Genera CSV e JSON con memoria privata, working set, CPU normalizzata, thread e handle. Non misura direttamente memoria GPU né latenza visiva.

Vedi [PERFORMANCE.md](docs/PERFORMANCE.md) per obiettivi e scenari.

## Provenienza e licenza

Base: Ada, revisione `5a1e17f040672a71685872b1b234e01d02a47bb5`.
Licenza mantenuta: Apache-2.0. Sono conservati LICENSE, NOTICE e README originale in docs/UPSTREAM-README.md. I file modificati riportano un avviso; il diff iniziale è in docs/initial-changes.patch.

Il progetto conserva la provenienza e la storia Git di Ada. Non include codice o asset di NotchPixel.
