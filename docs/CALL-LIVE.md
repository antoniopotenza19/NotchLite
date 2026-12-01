# Risposte AI su comando — preview 0.1.18

La trascrizione locale funziona anche senza AI. Il flusso corrente è **Trascrivi + AI**, poi **Rispondi** o **Ctrl+Caps Lock** quando vuoi elaborare la domanda. La prima scelta conferma l'acquisizione e abilita il permesso AI; non avvia Coach, worker AI, server o invii di trascrizione. La chat desktop non deve restare in esecuzione attiva. NotchLite non legge credenziali e non usa un'API key come ripiego.

## Confine della domanda e ascolto continuo

Il comando raccoglie i campioni già consegnati ad `AudioMonitor` e sigilla la porzione corrente. È un confine del controller, non una misura dell'istante hardware esatto della pressione. Il segmento finale viene chiuso e il controller attende che tutti gli esiti ASR fino a quel confine siano arrivati prima di creare il lavoro AI. Non invia soltanto il testo che era già comparso sullo schermo.

Durante questa attesa e la generazione, l'acquisizione e la trascrizione proseguono: le nuove frasi restano per il prossimo invio. Una sola domanda può essere in attesa o elaborazione; doppi clic e tasti ripetuti non creano altre richieste. Dopo un errore, **Rispondi** riprova esplicitamente la stessa domanda sigillata, con contesto e lingua fissati a quel confine. Nessun nuovo tentativo viene avviato dal semplice arrivo di testo.

La risposta richiede due sezioni: **Domanda riletta:** e **Risposta suggerita:**; in EN sono **Question reviewed:** e **Suggested answer:**. La revisione deve conservare negazioni, numeri, identificatori e incertezze, correggendo soltanto errori ASR evidenti. L'originale rimane nella trascrizione. Una domanda ambigua può produrre una richiesta di chiarimento; la revisione AI può comunque sbagliare.

La scorciatoia è registrata con pannello visibile e sessione **Trascrivi + AI** confermata; non sposta il focus. Durante un lavoro resta riservata ma non invia duplicati. Se la registrazione fallisce, un avviso indica il pulsante **Rispondi**, che rimane disponibile. Nascondere o minimizzare il pannello, Stop o chiuderlo ritira la scorciatoia. Cambi monitor/DPI o impostazioni interrompono il lavoro e richiedono una nuova conferma.

Il percorso audio rispetta la sorgente confermata: processo e figli oppure **Uscita audio · nome dispositivo**. La modalità di uscita, richiesta esplicitamente dall'utente il 1 dicembre 2026, acquisisce il mix di tutte le app riprodotte su quel dispositivo. Il microfono resta escluso. Non è un ripiego automatico da una sorgente per app: richiede scelta e nuovo consenso. Notifiche, altre schede, un tuo audio riprodotto o un'eco remota possono comparire; non c'è separazione dei parlanti. L'uscita è legata all'ID esatto, non segue un altro predefinito e si ferma se viene rimossa o invalidata. NotchLite non cambia il routing audio o le impostazioni di Windows. [Uso e sorgente](CALL-ASSISTANT.md), [call C++ in inglese](CPP-CALL.md).

## Connessione e limiti

Solo dopo il comando, completata la barriera ASR, il lavoro AI controlla o avvia il daemon canonico tramite il gestore ufficiale già usato dalla dashboard. Il daemon può essere già in esecuzione per altri client; il percorso call non lo avvia alla sola conferma. Usa un proprio proxy e non modifica le chat esistenti. Provider e protocollo restano invariati: il server verificato è `0.171.0-alpha.13.2`; versioni/metodi incompatibili producono un errore visibile. Il modello effettivo segue la configurazione del server ed è mostrato quando restituito: la scelta della sorgente audio nella 0.1.18 non cambia il modello.

Ogni lavoro crea una chat tecnica persistente con sole istruzioni statiche e un turno di preparazione `PRONTO`. Domanda e contesto vengono inviati a `thread/sample`: un fork temporaneo intercetta una risposta prima dell'esecuzione degli strumenti e viene rimosso. Risposte non testuali vengono scartate; `disableMcp`, ambiente, hook e ricerca web disabilitati restano parte della policy. I dati della call non vengono inoltrati a `turn/start`.

Il buffer domanda contiene al massimo **16 KiB UTF-8 o 256 unità ASR**. Se supera il limite, nessuna domanda incompleta viene inviata: premi **Stop** e conferma una nuova sessione. Il testo visibile è una finestra recente, non l'intera registrazione. L'attesa del completamento ASR scade dopo **45 secondi**; il lavoro AI finito ha limite **85 secondi**, compresa la preparazione. Non sono tempi di risposta garantiti e non viene promessa una risposta entro due secondi.

Il contesto accettato resta limitato a 2048 byte. Ogni prompt rispetta 4000 byte UTF-8 dopo codifica JSON e istruzioni; un contesto troppo espanso viene rifiutato prima dell'avvio. Una domanda lunga viene suddivisa in appunti e ridotta prima della revisione finale, entro i limiti del lavoro; può consumare più richieste. Le risposte hanno al massimo 4096 byte. Il percorso corrente non usa la vecchia finestra automatica degli ultimi 2500 byte come intera domanda.

In Controlli compaiono preparazione, modello restituito, richieste (incluso il turno iniziale), token noti e quota quando disponibili. I token possono essere parziali e la percentuale riguarda l'account; non è una misura esclusiva della call. Le richieste consumano i limiti dell'abbonamento. L'audio resta locale; il servizio online riceve il testo inviato ai campioni secondo le condizioni dell'account.

**Stop** cancella acquisizione, porzione sigillata, coda nuova e lavoro AI, lasciando il testo già visibile. Risultati tardivi non vengono pubblicati. Il worker richiede cancellazione del proprio campione, interruzione dell'eventuale turno tecnico e archiviazione della propria chat; non arresta il daemon condiviso. La UI attende al massimo circa 900 ms il worker AI; la pulizia remota può proseguire con timeout. Una conferma del server non prova l'interruzione immediata di ogni elaborazione e l'archiviazione non è cancellazione permanente.

Stato della build e verifiche correnti: [output19/STATUS.md](loops/output19/STATUS.md). Il flusso di invio manuale e il replay C++ della 0.1.16 restano nel [record storico](loops/manual17/STATUS.md). I record precedenti rimangono storici. Test e replay sintetici non provano accuratezza, latenza o resa del pannello durante una call reale Teams/Discord. Nel controllo reale di 12 secondi sull'uscita scelta dall'utente, il coordinatore ha osservato PCM con segnale e completamento senza errore; i campioni sono stati scartati, senza aprire microfono, ASR, AI o GUI. È una verifica del percorso audio, non della risposta AI, di cuffie o di una call Teams. [Report dei livelli](loops/output19/OUTPUT-LEVEL.json).

## Diagnostiche legacy: worker continuo e fixture IPC

I comandi seguenti sono mantenuti per verificare i componenti storici. L'attuale `CallSession` **non avvia `Coach::start` né il listener IPC manuale**: `--call-await` e `--call-suggest` non leggono o aggiornano la sessione di produzione 0.1.18. Non usarli per collegare una chat desktop alla call corrente.

```powershell
.\notchlite.exe --call-ai-check
.\notchlite.exe --call-cpp-check
```

`--call-ai-check` usa frasi sintetiche fisse e il vecchio worker: chiede una risposta, poi un secondo campione da cancellare dopo l'invio. Riporta risposta, metriche disponibili e durata di Stop. `--call-cpp-check` invia tre domande C++ sintetiche nel percorso continuo English. Entrambi usano il servizio configurato e consumano quota; non acquisiscono audio né aprono GUI. Non esercitano l'intero flusso corrente tasto → barriera ASR → revisione e non certificano correttezza C++ o mancata esecuzione dinamica di strumenti. La cadenza storica del worker (2/4 secondi) non è una latenza promessa né uno scheduler attivo nella call corrente.

La fixture IPC usa `127.0.0.1`, una porta temporanea e un token casuale di 256 bit. Il protocollo binario `NLC1` non è HTTP. `%LOCALAPPDATA%/NotchLite/call-coach.json` contiene indirizzo, token, identità e generazione con ACL proprietario/SYSTEM. Testo e suggerimenti restano in memoria; la chiusura della fixture rimuove il proprio file.

Per una prova deliberata della fixture, un primo client può avviare:

```powershell
.\notchlite.exe --call-coach-check
# Variante: percorso assoluto locale di un TXT di prova già preparato.
$testFile = (Resolve-Path -LiteralPath '.\trascrizione-di-prova.txt').Path
.\notchlite.exe --call-coach-check --text-file $testFile
```

Sono alternative: la fixture resta aperta fino a 60 secondi con frase sintetica o file scelto; non invoca modelli né audio. Un secondo client diagnostico può usare:

```powershell
.\notchlite.exe --call-await --cursor 0 --timeout-seconds 20
# JSON già preparato in UTF-8 senza BOM, con percorso assoluto locale.
$replyFile = (Resolve-Path -LiteralPath '.\risposta.json').Path
.\notchlite.exe --call-suggest --input-file $replyFile
```

`--call-await` attende al massimo 25 secondi e restituisce `session_id`, `generation`, `sequence`, `context` e `transcript` marcati non fidati. La risposta contiene `session_id`, `generation`, `sequence` e `text`, anche via standard input. Non interpolare testo in shell. Il cursore deve appartenere alla fixture corrente, avere meno di 60 secondi e non essere già stato risposto. La finestra manuale è 5000 byte, il contesto 2048 e la risposta 4096. Questi limiti IPC sono distinti dal buffer domanda di produzione.

## Contratto verificato alla fonte

Il percorso dipende dall'API sperimentale del CLI verificato, non da un'API stabile per applicazioni terze. Il comportamento di intercettazione e pulizia è stato letto nella [fonte ufficiale `thread_sample.rs`](https://github.com/openai/codex/blob/ad9d659a8491fc5169a00dcf7b7e6ca8a87adf69/codex-rs/app-server/src/thread_sample.rs). Una modifica del contratto richiede nuova verifica prima di ampliare la compatibilità.
