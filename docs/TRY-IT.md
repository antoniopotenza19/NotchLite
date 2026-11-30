# Provare NotchLite

La preview di questo branch 0.1.16 include **Settings > Codex dashboard** e **Call assistant**, entrambi spenti inizialmente. I pannelli sono ancorati al secondario, rispettivamente in alto a sinistra e a destra. Con più secondari usa **Assistant monitor**; senza un secondario valido non ripiegano sul primario.

Il bridge si collega a un daemon Codex locale condiviso, usando l'accesso ChatGPT del CLI ufficiale. Sul PC di sviluppo il server è già stato preparato. Nel pannello puoi inserire la cartella del progetto, premere **Nuova chat** e poi **Send**; le nuove chat partono in sola lettura. **Avvia server locale** serve quando il pacchetto ufficiale completo è installato ma il server è spento. Per un altro PC: [preparazione del server](CODEX-SHARED-SERVER.md).

Le chat già aperte nell'attuale Codex Desktop incorporato **restano separate**. Token e limiti vengono dal server, RAM/CPU sono totali dei processi osservati, non costi per chat. Domande ricevute hanno risposte esplicite; autorizzazioni richiedono un client collegato allo stesso server. [Dettagli e limiti](CODEX-DASHBOARD.md).

Per le call prepara il motore con `tools/Setup-CallTranscription.ps1` (già fatto sul PC di sviluppo), abilita **Call assistant**, verifica la sorgente in **Controlli** e scegli **Trascrivi** oppure **Trascrivi + AI**. La seconda scelta abilita il permesso AI: la trascrizione continua senza avviare worker AI, server o richieste finché premi **Rispondi** o **Ctrl+Alt+Spazio**. Il percorso call acquisisce soltanto l'audio riprodotto dall'app scelta, senza microfono né ripiego sull'audio di tutto Windows. Un tuo audio riprodotto dall'app o un'eco rimandata dall'interlocutore possono comunque comparire.

Dopo **Rispondi**, il pannello completa l'ASR della porzione acquisita, poi mostra domanda riletta e risposta suggerita conservando la trascrizione originale. Il confine comprende i campioni già consegnati ad `AudioMonitor` quando il comando viene elaborato, non l'istante hardware esatto del tasto. Le nuove frasi continuano ad accumularsi per il prossimo invio, anche mentre l'AI genera; un doppio invio durante il lavoro viene ignorato. In caso di errore, **Rispondi** riprova esplicitamente la stessa domanda sigillata. **Stop** annulla ascolto e richiesta AI, lasciando il testo già visibile.

La scorciatoia è disponibile con pannello visibile e sessione **Trascrivi + AI** confermata; non richiede di portare il pannello in primo piano. Se il tasto è occupato, un avviso indica di usare **Rispondi**. Nascondere o minimizzare il pannello, oppure Stop, ritira la scorciatoia. Il buffer domanda ha limite 16 KiB UTF-8 o 256 unità ASR: in caso di overflow premi Stop e conferma una nuova sessione; nessun testo incompleto viene inviato. Attesa ASR fino a 45 secondi, lavoro AI fino a 85 secondi: non sono tempi di risposta garantiti. [Uso e limiti](CALL-ASSISTANT.md), [percorso AI](CALL-LIVE.md), [stato delle verifiche](loops/manual17/STATUS.md). Il rilevamento non avvia nulla automaticamente.

**Tray only** e **Exclude from capture** sono attivi per impostazione predefinita e modificabili da Settings o menu tray. La seconda opzione richiede l’esclusione delle finestre proprie da catture compatibili; verifica l’anteprima della tua app di condivisione. Se Windows rifiuta la richiesta, il pannello resta nascosto: disattiva Exclude from capture dalla tray per recuperarlo senza esclusione. Il cambio impostazioni interrompe un ascolto in corso e richiede una nuova conferma. [Dettagli](SCREEN-PRIVACY.md).

Diagnostica senza finestre: `notchlite.exe --privacy-check` legge solo versione Windows e DWM, senza creare finestre né collaudare la cattura; `notchlite.exe --codex-check` verifica solo i metadati locali; `notchlite.exe --codex-connect-check` apre il bridge reale e legge account/quote, senza inviare messaggi. `--codex-server-start` richiede esplicitamente l'avvio persistente del daemon. Nessuno di questi comandi apre l'app grafica o modifica le preferenze NotchLite.

1. Scarica NotchLite-portatile.zip dalla sezione Releases del repository.
2. Estrai l'intera cartella.
3. Chiudi una precedente NotchLite eventualmente aperta, poi apri il nuovo notchlite.exe con un doppio clic. Non serve installare Rust.
4. Il pannello si apre in alto al centro del monitor scelto in **Settings > Notch monitor** e, con **Tray only** attivo, non compare in taskbar/Alt-Tab. Resta accessibile dall’icona della tray. La barra a icone cambia pagina; il nome della sezione compare sotto il contenuto. Ctrl+Tab/Ctrl+Shift+Tab cambiano pagina fuori dagli editor. Se la barra non entra, restano frecce e puntini.
5. Escape riduce il pannello alla capsula. Se stai scrivendo, il primo Escape annulla l'editor. La capsula si apre al passaggio del mouse; rilanciare l'EXE o usare Open panel dal menu la apre in modo persistente.

Il profilo iniziale attiva deposito file, attività e timer focus. Settings è l'ultima pagina e permette di abilitare gli altri moduli già presenti. Le funzioni avanzate della roadmap restano da realizzare. L'interfaccia ereditata è attualmente in inglese.

Nella 0.1.5 la prima riga di Settings, **Appearance**, passa fra Original, Graphite, Midnight e Rose e salva la scelta. Un profilo nuovo parte da Graphite; un profilo esistente senza questa voce conserva Original. Il cambio riguarda soltanto NotchLite: non applica temi o sfondi di Windows. Vedi [APPEARANCE.md](APPEARANCE.md).

La 0.1.4 aggiunge **Desktop clock**, spento di default. Quando vorrai collaudarlo, attivalo in Settings e torna al desktop per vederlo: la prima versione si nasconde quando un'altra app è attiva. Lo stesso interruttore lo disattiva. Posizione fissa sul monitor principale, ora 24 ore e data locale. È un modulo sperimentale non ancora avviato nella GUI; vedi [DESKTOP-CLOCK.md](DESKTOP-CLOCK.md).

Questa build è preparata con test e compilazione da riga di comando. La GUI dei preset e del widget non viene aperta durante la preparazione, per richiesta dell'utente. Resa e interazione richiedono ancora verifica.

La preview 0.1.6 aggiunge **Phone link (LAN)**, inizialmente spento: abilitalo in Settings, apri Telefono, scegli la rete e premi **Start QR pairing**. Usa la [companion Android/iPhone](COMPANION.md) per leggere il QR, confronta i codici e approva sul PC. Per ricevere un file devi accettarlo sul PC; per inviarlo seleziona Telefono e trascina un singolo file. Massimo 256 MiB per file. **Disconnect** termina la sessione. [Protocollo e limiti](PHONE-SHARE.md). Il QR non installa la companion iPhone, che richiede firma Apple. Il Bluetooth non è implementato.

Per uscire, fai clic destro sulla notch o sull'icona nell'area di notifica, quindi scegli **Exit**. Se l'icona è nascosta, apri le icone nascoste accanto all'orologio. Il menu sulla notch è nuovo nella 0.1.2 e resta da collaudare.

La modalità --background avvia soltanto la capsula, che si nasconde quando Windows segnala fullscreen/presentazione. Il pannello aperto esplicitamente resta visibile finché viene ridotto; la sospensione grafica riprende il normale comportamento della capsula.

I dati utente restano in %APPDATA%/NotchLite e %LOCALAPPDATA%/NotchLite; il pacchetto non abilita automaticamente l'avvio con Windows. La cartella dell'eseguibile è portabile, i dati seguono queste cartelle Windows.

Nel pannello call premi **Ingrandisci** per la modalità ampia o **Compatto** per quella standard. Trascina il bordo sinistro, inferiore o l’angolo inferiore sinistro per una misura personalizzata. Le dimensioni vengono salvate alla fine del gesto, senza interrompere i moduli. Sono limitate allo spazio sotto la notch e lasciano spazio alla dashboard quando aperta. **Non salvato** indica un errore di persistenza: premi il pulsante per riprovare.

Trascrizione 0.1.12: il setup propone Small CPU; per la GPU usa `tools/Setup-CallTranscription.ps1 -Model turbo -Backend vulkan -Device 0 -Threads 4`. Verifica il device sul tuo PC. Il setup non ascolta: Stop e nuova conferma applicano il profilo. Il pannello mostra il profilo della sessione e il modello AI restituito dal server. Leggi CALL-TRANSCRIPTION.md per provenienza, risorse e limiti.

Pannello call 0.1.13: la vista Lettura è dedicata a trascrizione e suggerimenti. Premi Controlli per scegliere sorgente, contesto e Trascrivi/Trascrivi + AI. La conferma riporta alla lettura; Stop rimane disponibile. La cornice glass richiede Windows 11 compatibile e trasparenza attiva; il testo resta opaco. In caso di testo assente vedi TEAMS-DIAGNOSTICS.md: nessuna call Teams reale è stata usata nelle prove.

Strumenti testuali 0.1.14: dopo **Stop**, premi **Riassumi** per il testo conservato (massimo 16 KiB, può mancare la parte iniziale della call). **Trad.IT / Trad.EN** elabora soltanto l'ultima frase completata, mantenendo l'originale. In **Controlli > Importa** scegli un TXT/Markdown locale UTF-8 fino a 2048 byte e verifica l'anteprima. L'importazione non invia testo; la richiesta AI parte da un'azione esplicita. **Esporta** salva il testo visibile in un file scelto. Stop annulla anche un lavoro testuale senza avviare l'audio. I riepiloghi lunghi possono richiedere più richieste e consumare più quota dell'abbonamento. Dettagli nel repository: `docs/loops/features/README.md`, incluso nel pacchetto come `loops/features/README.md`.

Per la call tecnica in inglese apri **Controlli**, scegli sorgente e **EN · English**, importa il contesto C++ se utile, poi **Trascrivi + AI**. La scelta EN agisce su trascrizione e risposte su comando; poi premi **Rispondi** alla fine della domanda. Vedi [CPP-CALL.md](CPP-CALL.md).
