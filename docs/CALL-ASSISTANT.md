# Assistente chiamate — preview 0.1.24

**Vista attuale 0.1.24:** forma 560×360 grafite approvata, solo Rispondi e Stop nella lettura; Controlli nella testata. Riassunto, export e traduzioni non sono più esposti. Per Rispondi avvia **Trascrivi + AI**, scegliendo lingua Auto per la prova IT/EN; non vengono inviate richieste automaticamente. [Uso e prove correnti](loops/capsule23/STATUS.md). Le descrizioni dei vecchi strumenti nelle sezioni storiche restano archiviate.

Abilita **Settings > Call assistant**. Il pannello parte in alto a destra sul
secondo monitor e propone **Trascrivi**, **Trascrivi + AI**, **Ignora** e
**Stop**. Il rilevamento di una possibile chiamata non avvia l'ascolto.

**Trascrivi** acquisisce la sorgente confermata — processo oppure uscita audio — e la trascrive localmente con Whisper. **Trascrivi + AI** abilita il permesso di inviare una domanda quando premi **Rispondi** o **Ctrl+Caps Lock**. La sola conferma non avvia Coach, worker AI, server o richieste: il testo continua ad accumularsi localmente. La modalità semplice non usa il server Codex.

## Uso

1. Prepara il motore locale con `tools/Setup-CallTranscription.ps1`.
2. Apri **Controlli** e verifica la sorgente. Puoi aprire manualmente Call assistant e scegliere **Uscita audio · nome dispositivo**, anche senza una call rilevata o una sessione Teams attiva. Le voci per app restano disponibili. Il campo obiettivo è facoltativo e serve alla modalità AI.
3. Scegli la lingua della nuova sessione: **EN · English** per una call in inglese, **IT · Italiano**, **Auto** o **Profilo**. Poi premi **Trascrivi** oppure **Trascrivi + AI**. L'indicatore rosso resta visibile durante avvio, ascolto e arresto; Stop rimane disponibile.
4. Il testo compare per frasi successive, dopo una pausa o un segmento di circa sei secondi. Il riconoscimento può commettere errori. In modalità AI, lascia terminare la domanda e premi **Rispondi** oppure **Ctrl+Caps Lock**.
5. Il comando raccoglie i campioni già consegnati ad `AudioMonitor` e sigilla la porzione corrente; non misura l'istante hardware esatto del tasto. Prima dell'invio AI attende tutti i risultati ASR fino a quel confine, anche la coda finale della domanda.
6. Il pannello mostra **Domanda riletta:** e **Risposta suggerita:** (in EN: **Question reviewed:** e **Suggested answer:**). Il testo ASR originale resta separato. La revisione corregge prudentemente soltanto errori evidenti e può chiedere un chiarimento; non rende certa una trascrizione dubbia.
7. La trascrizione continua per la domanda successiva anche durante la generazione AI. Un doppio invio durante il lavoro viene ignorato. Dopo un errore, **Rispondi** riprova esplicitamente la stessa domanda sigillata senza aggiungervi le frasi nuove; non parte un nuovo tentativo automaticamente.
8. **Stop** interrompe acquisizione e richieste AI, conservando il testo già visibile. **Close** chiude il pannello e interrompe il lavoro. Una nuova sessione richiede conferma.

La scorciatoia è disponibile soltanto con sessione **Trascrivi + AI** confermata e pannello visibile, anche senza portarlo in primo piano. Durante il lavoro resta riservata ma non invia duplicati. Se Windows non la registra perché occupata, compare un avviso e **Rispondi** resta utilizzabile. Nascondere/minimizzare il pannello o Stop ritira la scorciatoia; cambio reale della configurazione schermi o impostazioni richiede una nuova conferma. Il trascinamento manuale fra monitor conserva il lavoro.

**Settings > Notch monitor** sposta la notch principale fra gli schermi.
**Assistant monitor** sceglie separatamente il secondario dei pannelli.
Quando sono sullo stesso schermo, il pannello call lascia libera la fascia
della notch aperta. Titolo, font più grandi e le etichette **Trascrizione** e
**Risposta AI** separano le due aree; il testo segue le frasi nuove solo
se non hai scorso manualmente verso l'alto. [Monitor e limiti](MONITORS.md).

Sul PC di sviluppo il runtime locale è già preparato. Su un altro PC serve
il setup opzionale. Abilitare la pagina non conferma l'ascolto.

## Pannello grafite e posizione libera

La cornice DWM richiama un vetro leggero in Graphite, con corpo e aree di
lettura opachi. **Segoe UI Variable Text** allinea il pannello alla notch:
corpo 16, controlli 14, titolo 15 ed etichette 12 DIP. Il sistema può sostituire
il font se non disponibile. Trasparenza, contrasto elevato e risparmio
energetico conservano un fallback opaco; non ci sono nuovi timer o font da
scaricare. [Stile e limiti](APPEARANCE.md).

Trascina il titolo **Assistente call** per muovere il box anche fra
primo e secondo monitor, sotto la notch. Trascrizione e AI
continuano durante il gesto. Il pannello resta interamente nello spazio
disponibile e ricorda posizione relativa in DIP e monitor, senza ricaricare
settings o scrivere a ogni movimento. La misura resta nel file separato
`call-panel-size.json`; la posizione usa `call-panel-position.json`.

Un **doppio clic sul titolo** ripristina la posizione automatica in alto a
destra. Se i pannelli non entrano, la posizione manuale è mantenuta e viene
mostrato un avviso. Il resize dai bordi già disponibili e i pulsanti
Ingrandisci/Compatto restano attivi. In modalità manuale puoi collocare il
box sopra la dashboard; gli aggiornamenti del testo non lo riancorano.
**Non salvato** sul pulsante permette di riprovare il salvataggio del layout.
Il doppio clic ripristina il secondario scelto in Assistant monitor. Cambiare
l’impostazione o scollegare uno schermo mantiene la normale nuova conferma.

Il box resta una finestra separata `WS_EX_TOOLWINDOW`, con richiesta di
esclusione dalle catture applicata prima di mostrarla. Spostarlo conserva
l’HWND e la richiesta. Per condividere una singola finestra mantieni
**Exclude from capture** attivo e controlla l’anteprima nel client usato:
la protezione Windows non garantisce tutti i percorsi di acquisizione.
[Condivisione e limiti](SCREEN-PRIVACY.md).

## Chat AI

Solo dopo **Rispondi**, completata la trascrizione della porzione sigillata, parte un lavoro AI finito sul server Codex locale condiviso. Non richiede che questa chat desktop continui a lavorare. Preparazione, generazione ed errori sono visibili; modello effettivo e contatori disponibili compaiono in Controlli. Serve un server ufficiale compatibile: [preparazione](CODEX-SHARED-SERVER.md), [protocollo e limiti](CALL-LIVE.md).

L'audio resta nel motore locale; la domanda trascritta e il contesto accettato vengono inviati al servizio AI solo su comando. Il collegamento conserva `thread/sample`, campionamenti temporanei e nessuna esecuzione di strumenti dal testo della call. Il seed persistente contiene solo istruzioni statiche. Non copia credenziali, non aggiunge testo alle chat già aperte e non usa una chiave API con fatturazione separata. Le richieste consumano i limiti dell'abbonamento; token parziali e quota dell'account non sono costi esclusivi della call. Un errore AI lascia proseguire la trascrizione. Stop revoca entrambe le attività.

Il vecchio Coach continuo e il listener IPC manuale non sono avviati dall'attuale `CallSession`. I comandi conservati in CALL-LIVE.md servono a diagnostiche legacy, non a collegare questa chat al pannello corrente.
Le chat già aperte nel server incorporato di Codex Desktop restano distinte
dalla dashboard su server condiviso descritta in CODEX-DASHBOARD.md. Il
ponte call è un'integrazione testuale separata.

## Ambito e rilevamento

Il menu della sorgente distingue due ambiti, entrambi con conferma esplicita:

| Scelta | Audio acquisito |
| --- | --- |
| Processo esatto o Teams · intera app | Audio del processo indicato e dei figli verificati; richiede una sessione render attiva |
| Uscita audio · nome dispositivo | Mix di tutte le app riprodotte su quella cuffia, altoparlante o altra uscita Windows; non richiede Teams attivo |

Il microfono resta escluso. Le modalità non separano i parlanti: contenuti di altre schede, notifiche, un tuo audio riprodotto o un'eco remota possono entrare nel loro rispettivo ambito. Per l'uscita questo comprende esplicitamente tutte le app sul dispositivo, come richiesto dall'utente il 1 dicembre 2026. Tale scelta non è un fallback: una sorgente per app silenziosa non viene convertita automaticamente in cattura dell'uscita.

Per le cuffie apri **Call assistant → Controlli**, premi Stop se necessario, scegli la voce **Uscita audio** corretta e conferma **Trascrivi**. I marcatori **predefinita/comunicazioni** descrivono i ruoli Windows, non impongono una scelta. NotchLite non reindirizza Teams o altre app e non cambia i dispositivi predefiniti. Se l'app della call usa un'altra uscita, il suono di quella call non compare nella sorgente scelta.

Il consenso resta legato all'ID esatto dell'uscita. Il nome e un cambio del predefinito non fanno seguire un dispositivo diverso. Rimozione, invalidazione o errore interrompono l'ascolto; per ripartire conferma nuovamente una sorgente disponibile. Stop richiede anch'esso un nuovo consenso. Le uscite sono proposte come scelte manuali e la loro presenza non provoca un avviso di chiamata o un ascolto automatico.

Il process loopback richiede Windows build 20348 o successiva; il loopback di uscita con eventi richiede build 15063 o successiva. Le due modalità usano il percorso PCM limitato del trascrittore. [Procedura e diagnostiche senza GUI](TEAMS-DIAGNOSTICS.md).

Il catalogo WASAPI correla sessioni render attive e notifiche communications/
ducking per identità di sessione. La musica da sola non prova una call.
Alcune app gestiscono il proprio mixer e non generano le notifiche previste;
per questo è disponibile la selezione manuale.
Anche notifiche di fine/inizio molto ravvicinate sulla stessa sessione
possono non produrre un nuovo suggerimento: il rilevamento è euristico.

Per le sorgenti per processo devono corrispondere PID, tempo di creazione e sessione. Per l'uscita deve restare disponibile lo stesso dispositivo render attivo. Perdita della sorgente, errore audio, cambio monitor/DPI o coda piena interrompono l'acquisizione. Nessun cambio sorgente o riavvio è automatico.

## Sorgente Teams e diagnosi audio

La proposta iniziale resta il processo esatto della sessione audio. Se senti la voce ma il pannello segnala silenzio, premi **Stop**, poi scegli esplicitamente **Microsoft Teams · intera app**, quando disponibile, e conferma prima **Trascrivi**. Verifica l'arrivo del testo prima di confermare, dopo un altro Stop, **Trascrivi + AI**. La variante parte da un antenato Teams verificato e comprende i suoi figli; include anche altri contenuti riprodotti da quei processi. Non cattura il microfono né tutto l'audio di Windows, e non separa i parlanti.

La variante richiede una catena Teams/WebView2 limitata, tempi di creazione coerenti e lo stesso percorso completo dell'eseguibile fra gli antenati Teams. Gli handle dei processi verificati restano aperti per controllarne la vita. L'opzione manca se non si verifica un antenato Teams distinto; non si passa automaticamente a un altro processo. Due voci esatte con lo stesso PID filtrano lo stesso processo e i figli, anche quando si appoggiano a sessioni native diverse: cambiare soltanto fra quelle voci non cambia l'ambito.

**Controlli** mostra massimo del meter della sorgente e massimo PCM dal consenso, su scala 0–32768, pacchetti, campioni e quanti pacchetti Windows ha segnalato come silenziosi. Il meter viene letto ogni due secondi: può perdere una voce breve, non distingue la voce dal rumore e non dimostra l'accuratezza del trascrittore. Meter e PCM non sono una misura comparativa calibrata, anche per possibili differenze di volume e istanti di lettura. Dopo Stop la diagnosi numerica resta in memoria fino al prossimo consenso; non è una registrazione dell'audio. [Procedura Teams](TEAMS-DIAGNOSTICS.md).

## Risorse e arresto

Il worker MTA possiede e rilascia le interfacce WASAPI. Callback tardive e
parametri posseduti restano validi; le attivazioni asincrone del process loopback pendenti sono limitate a due. Il client dell'uscita viene aperto soltanto dopo la conferma della sua identità. La coda contiene al massimo 32 blocchi PCM da 100 ms, mono 16 kHz.

Il controller forma segmenti limitati con una breve sovrapposizione ai tagli
forzati e conserva anche le risposte brevi. Deduplica soltanto segmenti
consecutivi effettivamente sovrapposti. Code STT e risultati sono limitati;
una coda piena interrompe la sessione senza sostituire segmenti in silenzio.

Stop revoca prima audio e generazioni, poi pulisce code e trascrittore.
Risultati tardivi non vengono inoltrati. Un errore fatale STT ferma l'ascolto.
Il buffer della domanda non ancora inviata contiene al massimo 16 KiB UTF-8 o 256 unità ASR. Se supera il limite, la trascrizione può continuare ma la domanda incompleta non viene inviata: premi Stop e conferma una nuova sessione. La vista testuale recente, anch'essa limitata, non è un archivio completo della chiamata.

L'attesa ASR della porzione sigillata ha limite 45 secondi; in caso di timeout puoi riprovare esplicitamente la stessa domanda. Il lavoro AI finito ha limite 85 secondi, inclusa la preparazione; domande lunghe possono richiedere più campioni testuali. Questi sono limiti operativi, non una promessa di risposta rapida o entro due secondi.

Il testo recente resta nella memoria del pannello. Whisper usa file WAV/testo
temporanei con ACL proprietario/SYSTEM, normalmente eliminati al termine o
su Stop; un crash può lasciare residui. Vedere
[CALL-TRANSCRIPTION.md](CALL-TRANSCRIPTION.md) per modello, licenze e misure
del solo Whisper. La RAM della GUI durante una call reale non è misurata.

## Verifiche

La 0.1.21 ha **246 test locali e build release passati** su sorgenti congelati. Impronte e limiti sono nel [registro polish22](loops/polish22/STATUS.md). Il controllo GDI storico della 0.1.20 su DC in memoria conferma la famiglia richiesta senza creare finestre; non prova la resa visiva. Desktop, trascinamento reale, DPI nativo, tempi della notch, hotkey, condivisione e RAM della nuova UI restano da collaudare. La misura di uscita audio qui sotto resta storica della 0.1.18.

I test di layout e segmentazione sono distinti dalle prove su file audio e dalla cattura reale. Stato, build e misure effettive della preview **0.1.18** sono in [output19/STATUS.md](loops/output19/STATUS.md). Il coordinatore ha riportato 226 test locali e build GNU su sorgenti fermi, più la lettura di sette uscite e una sessione nativa senza cattura.

Dopo la scelta esplicita dell'utente, il coordinatore ha eseguito anche il controllo reale di 12 secondi sull'uscita selezionata: completato senza errore, ascolto osservato, 1198 pacchetti e 191649 campioni, picco PCM 3977/32768 e zero pacchetti segnalati silenziosi da Windows. I campioni sono stati scartati senza salvarli; microfono, ASR, AI e GUI non sono stati avviati. Questo verifica l'arrivo di PCM dal dispositivo scelto, non una cuffia, una call Teams o l'accuratezza del testo. [Contatori sanitizzati](loops/output19/OUTPUT-LEVEL.json).

Il [record 0.1.17](loops/teams18/STATUS.md), con 220 test locali e build GNU su sorgenti fermi, riguarda la variante per processo Teams e un controllo solo metadati a call finita. Non collauda questa nuova cattura di uscita. Il record della 0.1.16 resta in [manual17/STATUS.md](loops/manual17/STATUS.md).
Il precedente
[record 0.1.14](review/iteration-14/VALIDATION.json) resta storico. Il confronto
italiano usa ora anche parlato pubblico FLEURS e segmentazione Rust reale;
non certifica l'accuratezza della tua call Discord.
Il replay 0.1.16 usa due WAV sintetici inglesi attraverso sessione, STT e lavoro AI finito: la prima richiesta riguarda unique/shared_ptr, la seconda move semantics; il testo originale conserva entrambe. Il modello osservato è `gpt-6.1-sol`. Le durate di circa 8,5 e 8,6 secondi misurano avvio del worker → risultato e Stop, escludendo l'ASR precedente; non sono latenze complete della call. [Evidenza replay](loops/manual17/REPLAY.json), [validazione](loops/manual17/VALIDATION.json). Nessuna prova del tasto OS, cattura reale, GUI o RAM durante la call è implicata.

Il collaudo sintetico non richiede microfono o registrazione della tua chiamata.

La 0.1.12 mostra il profilo Whisper della sessione e, in modalità AI, il
modello effettivamente restituito dal server Codex. Nel replay storico
0.1.16 era `gpt-6.1-sol`; il modello segue la configurazione del server,
non è fissato nel codice della notch. Il solo trascrittore resta locale;
**Rispondi**, dopo il consenso **Trascrivi + AI**, invia testo al servizio
con l'accesso ChatGPT già previsto.
Il setup opzionale permette Turbo Vulkan o Small CPU: vedi
[motore locale e misure](CALL-TRANSCRIPTION.md). Stop e nuova conferma sono
necessari dopo un cambio profilo; il setup non avvia l'ascolto.

Fonti: [loopback del dispositivo render Microsoft](https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording),
[process loopback Microsoft](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/),
[ducking](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessionmanager2-registerducknotification),
[identità della sessione](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiovolumeducknotification-onvolumeducknotification),
[whisper.cpp](https://github.com/ggml-org/whisper.cpp).

Nella 0.1.13 il pannello parte in Lettura. Controlli contiene sorgente, contesto, profilo e contatori audio/ASR. La cattura confermata riporta alla lettura; Stop resta visibile. Avvisi distinguono nessun pacchetto, silenzio, input sotto soglia e motore in elaborazione. Gli errori di avvio monitor sono visibili anche con dashboard spenta. [Teams e diagnosi](TEAMS-DIAGNOSTICS.md). Il problema della call segnalata non è stato riprodotto.

Nella 0.1.14 **Riepilogo** è un'azione esplicita dopo Stop sul testo conservato; **Traduci IT/EN** usa l'ultima frase completata. Contesto da TXT/Markdown locale UTF-8, anteprima e salvataggio testo sono manuali. La richiesta testuale ha Stop e un limite di durata, senza accendere l'indicatore di ascolto. I lavori lunghi possono usare più campioni testuali e quota. [Funzioni e confini](loops/features/README.md), [prove e stato dei loop](loops/STATUS.md). Il campo diagnostico in Controlli è scorrevole, anche da tastiera. La resa grafica dei nuovi controlli non è stata osservata sul desktop.

## Lettura continua — 0.1.21

La selezione per copiare trascrizione/risposta viene conservata all’arrivo di nuove parole quando il prefisso del testo resta uguale. La selezione sospende il segui-coda; testo sostituito o tagliato dalla cronologia limitata può cancellarla. I soli aggiornamenti testuali non rifanno il layout di tutti i controlli. **Esc** nel gesto nativo ripristina anche dimensione desiderata e dashboard. [Evidenza e limiti delle interazioni](loops/polish22/STATUS.md).
