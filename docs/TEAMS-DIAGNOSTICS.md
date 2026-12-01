# Audio di Teams o dell'uscita scelta — preview 0.1.18

Se senti la voce ma NotchLite riceve silenzio, il punto da verificare è
la cattura prima del riconoscimento ASR. La 0.1.18 aggiunge una scelta diretta
per l'uscita Windows, come richiesto dall'utente il 1 dicembre 2026:
**Uscita audio · nome dispositivo**. Non occorre una sessione Teams attiva.
Questa modalità si affianca alle sorgenti per processo e non ne diventa
un ripiego automatico.

## Usare l'audio delle cuffie

1. Abilita **Settings > Call assistant** e apri manualmente il pannello,
   poi **Controlli**. Se sta ascoltando, premi prima **Stop**.
2. Nello stesso menu delle app scegli **Uscita audio · nome dispositivo**.
   I marcatori **predefinita/comunicazioni** sono informazioni sui ruoli
   Windows: scegli l'uscita su cui senti davvero la call.
3. Verifica l'ambito indicato: **tutte le app su questa uscita**, microfono
   escluso. Possono rientrare notifiche, altre schede, un tuo audio riprodotto
   e un'eco remota; non vengono separati i parlanti.
4. Conferma **Trascrivi** e verifica il testo mentre viene riprodotta voce.
   NotchLite non sposta l'audio di Teams né cambia l'uscita di altre app:
   una call riprodotta su un dispositivo diverso non entra nella scelta.
5. Dopo Stop, puoi confermare **Trascrivi + AI**. Alla fine della domanda,
   **Rispondi** o **Ctrl+Caps Lock** richiede la rilettura e la risposta;
   la trascrizione continua per la domanda seguente.

La sorgente resta legata all'ID esatto del dispositivo scelto. Il nome non
è una regola per cercarne un altro: una rinomina non seleziona un dispositivo
diverso e un cambio del predefinito non fa seguire un'altra uscita. Stop,
disconnessione, invalidazione o errore interrompono il lavoro. Per ripartire
occorre un nuovo consenso, sulla stessa uscita se disponibile oppure su
un'altra scelta esplicitamente. Non si apre il microfono, non si
cambiano le impostazioni audio di Windows e non si passa automaticamente
da una sorgente per app a una sorgente di uscita.

## Sorgenti per processo, ancora disponibili

La proposta iniziale di una possibile call resta il processo esatto della
sessione render. Se vuoi mantenere questo ambito, verifica app, PID e
contatori. Dopo Stop puoi scegliere **Microsoft Teams · intera app**, quando
è disponibile, e confermare nuovamente **Trascrivi**. Questa variante usa
un antenato Teams verificato e i suoi figli; non è il mix dell'uscita.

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
| Massimo sorgente | Meter della sessione o dell'uscita letto nel refresh, circa ogni due secondi; può perdere una voce breve e può non essere disponibile |
| Massimo PCM | Picco dei campioni ricevuti dal filtro confermato dall'inizio della sessione |
| Ultimo picco PCM | Ultimo pacchetto, che può essere silenzioso durante una pausa |
| Segnalati silenziosi da Windows | Numero di pacchetti con flag SILENT restituito da Windows; distinto dal semplice picco basso |
| Pacchetti/campioni | Attività della cattura, non una prova che contenga la voce desiderata |

Un livello non identifica la voce e non dimostra accuratezza ASR. Meter e
PCM possono riferirsi a istanti o fasi di volume differenti: il loro rapporto
non è una misura calibrata della perdita di segnale. Una lettura quasi zero
successiva non smentisce che la voce fosse udibile durante il problema.

Un massimo della sorgente positivo con PCM fermo a zero orienta il controllo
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
| Nessun audio ricevuto dopo 12 s | Non arrivano pacchetti dalla sorgente confermata |
| Campioni silenziosi da almeno 12 s | Nessun picco PCM sopra il piccolo limite di segnale nella finestra; può essere una pausa o un problema di cattura |
| Audio ricevuto, ma sotto soglia | Il gate vocale non ha ancora rilevato campioni sufficienti per un segmento parlato |
| Segmenti > 0, esiti ancora assenti | Il motore locale sta elaborando; errori e timeout sono riportati |
| Esiti vuoti | Il motore restituisce testo vuoto; controlla sorgente, lingua e profilo |
| Sessione non disponibile | Proprietario o identità cambiati: scegli nuovamente e conferma |

## Diagnostica da riga di comando

Le tre diagnostiche hanno scopi diversi:

| Comando | Cosa apre e restituisce |
| --- | --- |
| `--call-audio-check` | Solo metadati e conteggi del catalogo, senza cattura o identificatori stampati |
| `--call-output-list` | Solo elenco delle uscite render attive, con ID esatto e nome locale; nessun client di cattura |
| `--call-output-check --output-id ID [--seconds 2..30]` | Apre deliberatamente il loopback dell'uscita indicata per un controllo dei livelli; scarta i campioni senza salvarli o trascriverli |

Il controllo dei livelli imposta il limite richiesto (predefinito:10s),
poi richiede Stop. Non apre finestre o microfono e non invoca Whisper o AI.
Deve ricevere un ID della lista: non sceglie da solo la prima uscita, non
segue il predefinito e non passa a un'altra uscita se l'ID non è disponibile.
L'elenco contiene nomi e identificatori locali del PC: tienili fuori da
Git e rimuovili dai rapporti pubblici.

Usa argomenti separati, senza interpolare l'ID in una stringa di shell.
Questo esempio Python elenca le uscite e richiede una selezione esplicita;
il secondo comando apre la cattura solo dopo quella scelta:

```python
import json
import subprocess
from pathlib import Path

exe = Path(r"C:\percorso\NotchLite\notchlite.exe")

def run_json(args):
    result = subprocess.run(
        [str(exe), *args], shell=False, capture_output=True,
        encoding="utf-8", check=True, timeout=45,
        creationflags=subprocess.CREATE_NO_WINDOW,
    )
    return json.loads(result.stdout)

outputs = run_json(["--call-output-list"])["outputs"]
if not outputs:
    raise RuntimeError("Nessuna uscita attiva disponibile")
for index, output in enumerate(outputs):
    print(index, output["label"])
index = int(input("Indice dell'uscita da verificare: "))
if not 0 <= index < len(outputs):
    raise ValueError("Nessuna uscita valida selezionata")
selected = outputs[index]
report = run_json([
    "--call-output-check", "--output-id", selected["id"],
    "--seconds", "10",
])
print(report)
```

Leggi `completed`, `error`, `listeningObserved`, `packets`, `samples`,
`peakPcm` e `silentPackets`. Un `aboveDigitalSilence` positivo indica solo
un picco PCM sopra il piccolo limite digitale, non una parola riconosciuta
né una trascrizione corretta. Un esito tecnico completato non certifica
che la voce desiderata fosse presente. Il JSON del controllo contiene
soltanto dati e contatori, non campioni PCM; anche il nome locale dell'uscita
va tolto prima di pubblicare il report.

I conteggi delle sorgenti sono distinti dalle sessioni. Per il catalogo
pubblicato, `selectableSources` è la somma di `activeRenderSessions`,
`teamsTreeOptions` e `outputDevices`. Due sessioni native, due varianti Teams
e tre uscite costituiscono sette scelte, non sette sessioni native.

Le sessioni render e gli eventi communications/ducking restano indizi di
possibile call, non consenso all'ascolto. La presenza di una cuffia o di
un altoparlante non propone da sola una chiamata e non avvia la cattura.

## Stato delle prove

La 0.1.18 prepara una cattura diretta dell'uscita scelta, ma una nuova voce
nel menu non dimostra che la call Teams segnalata sia risolta. Build, prove
e limiti effettivi sono registrati dal coordinatore in
[output19/STATUS.md](loops/output19/STATUS.md). Il coordinatore ha riportato
**226 test locali e build release GNU** su sorgenti fermi, più un controllo
solo metadati con sette uscite e una sessione nativa, senza sessioni Teams.
Quel controllo ha verificato l'elenco, senza aprire una cattura. Il rifiuto di un ID inesistente è stato verificato prima della conferma, senza aprire audio.

Successivamente, dopo la scelta esplicita dell'utente, il coordinatore ha
eseguito `--call-output-check` sull'ID esatto dell'uscita selezionata per
12 secondi. Il [report sanitizzato](loops/output19/OUTPUT-LEVEL.json) registra:

| Risultato | Valore osservato |
| --- | --- |
| Completato / errore | true / nessuno |
| Ascolto osservato | true |
| Durata trascorsa | 12016 ms |
| Pacchetti / campioni | 1198 / 191649 |
| Picco PCM | 3977 / 32768 |
| Pacchetti segnalati silenziosi | 0 |
| Sopra il silenzio digitale | true |

È una prova reale dell'arrivo di PCM dall'uscita scelta dall'utente. I
campioni sono stati scartati senza salvarli; non sono stati aperti microfono,
Whisper, AI o GUI. Non è una prova di cuffie, di conversazione Teams o di
accuratezza ASR. Il nome e l'ID del dispositivo non sono inclusi nei rapporti
pubblici. La causa della precedente cattura Teams silenziosa resta distinta
da questa verifica riuscita del percorso di uscita.

Su questo PC la copia chiusa è stata aggiornata dalla 0.1.17 alla 0.1.18 con backup e hash verificati; profilo Whisper e impostazioni sono rimasti invariati, senza avvio della GUI. Questo aggiornamento locale non vale automaticamente per altri PC.

La call originaria è terminata prima della diagnosi coordinata: sentire la
voce mentre appariva l'avviso resta un dato dell'utente, non smentito dai
successivi picchi quasi nulli fuori da quell'intervallo. Il record della
0.1.17, con 220 test e nuova sorgente Teams, è
[teams18/STATUS.md](loops/teams18/STATUS.md); non è una prova della modalità
uscita della 0.1.18. I replay ASR e AI precedenti restano storici.

Fonti: [loopback del dispositivo render Microsoft](https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording),
[sample Microsoft process loopback](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/),
[GetProcessId e stream switching](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessioncontrol2-getprocessid).

## Discontinuità e livelli — 0.1.24

La lettura audio precede il catalogo dei dispositivi; durante avvio/ascolto/arresto il catalogo è rinviato e il suo meter non è campionato. I contatori e i livelli PCM restano aggiornati. Si richiede un buffer render di 200 ms senza attesa aggiunta; una reale perdita successiva al primo pacchetto arresta ancora la sessione e richiede conferma, senza sorgente alternativa.

La 0.1.21 si è fermata con lo stesso errore su Realtek dopo 5079 ms; i probe 0.1.22/0.1.23 hanno completato 12 s. Un controllo simultaneo ha letto lo stesso picco 39 dal meter Windows e dai PCM. Non sono prove di accuratezza della voce. Il PCM debole è preparato per la trascrizione con gain≤32, senza alterare questi livelli grezzi o il volume Windows. [Record corrente e limiti](loops/capsule23/STATUS.md).
