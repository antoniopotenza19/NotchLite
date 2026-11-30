# Teams: voce udibile ma cattura silenziosa — preview 0.1.17

La comparsa del pannello usa metadati e non prova l'arrivo di voce.
Se senti chiaramente l'altra persona ma NotchLite segnala silenzio,
la diagnosi riguarda il percorso audio prima del riconoscimento ASR.
La causa della chiamata segnalata resta da dimostrare: la call è terminata
prima della verifica della cattura e l'app installata osservata era 0.1.13.
Successivamente, su questo PC, la copia installata ferma è stata aggiornata
alla 0.1.17 con backup verificato, senza avviare la GUI né cambiare profilo
o impostazioni. Il pacchetto non aggiorna automaticamente altri PC.

## Prova delle sorgenti

1. Apri **Controlli** e verifica app, PID e ambito della sorgente.
2. La proposta iniziale resta il **processo esatto** della sessione render.
   Premi **Trascrivi** per verificare prima la trascrizione senza richieste AI.
3. Se la voce è udibile ma il testo non arriva, leggi la diagnosi in Controlli
   mentre l'altra persona parla. Premi **Stop** per conservare i numeri.
4. Se disponibile, seleziona esplicitamente **Microsoft Teams · intera app**,
   poi conferma nuovamente **Trascrivi**. Questa è una diversa scelta di
   ambito e consenso; non viene attivata automaticamente dopo un errore.
5. Dopo aver verificato l'arrivo del testo, Stop e nuova conferma
   **Trascrivi + AI** abilitano il pulsante **Rispondi** / **Ctrl+Caps Lock**.
   La risposta AI parte dal comando; durante la risposta la trascrizione continua.

Due voci con lo stesso PID e lo stesso ambito applicano lo stesso filtro
processo+figli, anche se rappresentano sessioni native diverse. Passare
soltanto dall'una all'altra non cambia ciò che il loopback acquisisce.

## Ambito della scelta intera app

La variante usa un antenato Teams distinto dal proprietario esatto e il
suo sottoalbero. La catena Teams/WebView2 è limitata e verificata tramite
tempi di creazione; i processi Teams attraversati devono avere lo stesso
percorso completo dell'eseguibile. Gli handle dei processi del prefisso
verificato restano aperti per controllarne la vita. Un launcher fuori dal
prefisso non entra nella cattura: non si promette di trovare il processo
più alto di Windows o ogni istanza Teams separata.

L'opzione non compare se non si verifica un antenato distinto. Un cambio
proprietario o identità, o la fine di un processo necessario, interrompe il
vecchio ascolto e richiede nuova conferma. Non si passa implicitamente a
un fratello, a un'altra istanza Teams o al mix di tutto il PC.

L'ambito include i contenuti riprodotti dai processi figli, che possono
comprendere altri suoni Teams. Il microfono resta escluso; un tuo audio
riprodotto dall'app o un'eco remota possono rientrare. Non c'è separazione
automatica dei parlanti.

## Leggere i contatori

In **Controlli** trovi processo della sessione e processo catturato,
massimi dal consenso, pacchetti e campioni. I massimi sono su scala 0–32768:

| Dato | Interpretazione e limite |
| --- | --- |
| Massimo sessione | Meter WASAPI letto ogni due secondi; può perdere una voce breve e può non essere disponibile |
| Massimo PCM | Picco dei campioni ricevuti dal filtro confermato dall'inizio della sessione |
| Ultimo picco PCM | Ultimo pacchetto, che può essere silenzioso durante una pausa |
| Segnalati silenziosi da Windows | Numero di pacchetti con flag SILENT restituito da Windows; distinto dal semplice picco basso |
| Pacchetti/campioni | Attività della cattura, non una prova che contenga la voce desiderata |

Un livello non identifica la voce e non dimostra accuratezza ASR. Meter e
PCM possono riferirsi a istanti o fasi di volume differenti: il loro rapporto
non è una misura calibrata della perdita di segnale. Una lettura quasi zero
successiva non smentisce che la voce fosse udibile durante il problema.

Un massimo di sessione positivo con PCM fermo a zero orienta il controllo
verso filtro, ambito o conversione, senza dimostrare da solo una causa.
PCM presente senza parole orienta invece ai passi successivi: lingua,
soglia vocale, segmenti ed esiti STT. Il massimo dall'inizio non prova che
stia arrivando voce proprio in quell'istante.

Dopo **Stop**, l'ultima diagnosi numerica rimane in memoria in Controlli
fino al successivo consenso. Questa memoria diagnostica contiene soltanto
numeri; i temporanei del trascrittore seguono le regole descritte in
[CALL-TRANSCRIPTION.md](CALL-TRANSCRIPTION.md). Chiudere il processo termina
anche la memoria diagnostica.

| Messaggio o dato | Significato |
| --- | --- |
| Ascolto spento | La rilevazione non ha avviato una cattura |
| Nessun audio ricevuto dopo 12 s | Non arrivano pacchetti dal processo confermato |
| Campioni silenziosi da almeno 12 s | Nessun picco PCM sopra il piccolo limite di segnale nella finestra; può essere una pausa o un problema di cattura |
| Audio ricevuto, ma sotto soglia | Il gate vocale non ha ancora rilevato campioni sufficienti per un segmento parlato |
| Segmenti > 0, esiti ancora assenti | Il motore locale sta elaborando; errori e timeout sono riportati |
| Esiti vuoti | Il motore restituisce testo vuoto; controlla sorgente, lingua e profilo |
| Sessione non disponibile | Proprietario o identità cambiati: scegli nuovamente e conferma |

## Rilevamento e diagnostica senza cattura

Sessioni render attive e notifiche communications/ducking sono indizi di
possibile call, non consenso all'ascolto. Una WebView2 viene associata a Teams
solo con antenati verificati; non ogni msedgewebview2.exe è Teams.
GetProcessId viene ricontrollato per non seguire proprietari cambiati o
sessioni ambigue.

`notchlite.exe --call-audio-check` osserva circa 2,2 secondi di metadati e
restituisce conteggi. Non apre la cattura o il microfono, non avvia Whisper
o GUI e non stampa PID, nomi o identificatori. Le opzioni di ambito sono
separate dalle sessioni: per esempio, due sessioni native con due varianti
Teams possono produrre **activeRenderSessions: 2**, **teamsTreeOptions: 2**
e **selectableSources: 4**. Quattro scelte non equivalgono a quattro sessioni.

## Stato delle prove

La nuova opzione e i contatori aiutano a verificare il caso reale, ma non
sono una soluzione Teams già collaudata in chiamata. In questo ciclo non
sono state eseguite nuove catture reali, prove desktop o nuovi replay ASR.
La causa originale resta aperta; non è dimostrato che cambiare cuffie,
modello o una voce duplicata risolva il problema. Build, test e limiti sono
registrati dal coordinatore in [teams18/STATUS.md](loops/teams18/STATUS.md).
Il coordinatore ha verificato **220 test locali e build release GNU** su
sorgenti fermi (`a398475`). Il controllo solo metadati dopo la fine della
call ha osservato una sessione nativa, zero sessioni Teams e zero opzioni
Teams: non dimostra l'acquisizione della voce o la disponibilità della nuova
scelta durante una call. I replay delle preview precedenti restano prove
del loro specifico scenario.

Fonti: [sample Microsoft process loopback](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/),
[GetProcessId e stream switching](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessioncontrol2-getprocessid).
