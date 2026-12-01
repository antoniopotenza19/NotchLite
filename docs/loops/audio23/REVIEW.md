# Revisione indipendente — audio23

Il revisore `audio_review23` ha letto il flusso completo e il diff dalla
preview 0.1.21 (`845f97b`), seguendo AGENTS e Ponytail Review. Nessuna modifica
al prodotto, esecuzione Cargo, apertura GUI, acquisizione audio, STT o
richiesta AI effettuata dal revisore.

## Che cosa cambia

Lettura e controlli della sorgente scelta precedono il lavoro completo del
catalogo Core Audio. Durante attivazione, acquisizione e arresto il catalogo
è rinviato, conservando notifiche e un aggiornamento dopo Stop. Soltanto
l'uscita esplicita richiede 200 ms di capacità del buffer; la modalità per
processo conserva il valore precedente. Non viene aggiunta un'attesa per
riempire il buffer.

## Risultato della lettura

Nessun difetto concreto aperto nel diff dei due moduli audio congelati.
La correzione rimuove un rischio osservabile nel codice: prima la stessa
MTA enumerava dispositivi, sessioni e processi prima di leggere i pacchetti,
con chiamate COM senza un limite temporale. Non è stato dimostrato che
questo lavoro abbia causato la discontinuità specifica riportata dall'utente.

Controlli conservati nel percorso corrente:

- `selected_live` continua a interrogare endpoint eRender/attivo oppure
  sessione attiva, PID corrente e processo posseduto, anche senza catalogo.
  `SourceGuard` resta nel poll. Nessun dispositivo predefinito o microfono
  sostituisce la sorgente confermata.
- `service_capture` viene eseguito prima del catalogo. Il blocco comprende
  l'oggetto Capture, una generazione desiderata nonzero e lo stato capture
  condiviso: copre anche attivazione pendente e teardown.
- Il flag dirty non viene consumato mentre si acquisisce. Un booleano
  deferred forza un refresh appena torna inattivo; successivi cicli inattivi
  conservano la cadenza normale. Il normale wait rimane, senza spin sul dirty.
- DuckEnd, overflow, Stop, generazione revocata e controlli di identità
  restano sul percorso servito; non dipendono dall'enumerazione completa.
- Il primo pacchetto aveva già il trattamento speciale. Una discontinuità
  successiva resta errore: la generazione viene revocata, PCM pendente
  cancellato e il coordinatore arresta STT/lavoro AI. Una domanda con un
  buco audio non viene accettata silenziosamente come completa.
- Nessun thread, dipendenza o archivio audio viene aggiunto.

La regressione nuova usa `CatalogRefresh::due`, la decisione chiamata in
produzione, con sequenza iniziale/inattivo, attivazione, notifica durante
acquisizione, arresto, refresh immediato e ritorno alla cadenza. Include
refresh periodico già scaduto mentre occupato. Non simula tempi del driver.
Test e build effettivamente eseguiti appartengono al coordinatore e sono
registrati nel relativo VALIDATION.json.

## Accuratezza della diagnostica

Con il catalogo rinviato, `session_peak_max` viene azzerato all'avvio e non
è campionato ogni 2 s durante l'ascolto. Il vecchio testo in
`assist.rs::audio_diagnostics` deve quindi indicare il mancato campionamento,
mentre i contatori e i picchi PCM restano aggiornati dal drain.
Il chiamante è stato verificato dopo la correzione: indica ora
`non campionata durante ascolto`, separando il meter sorgente dai picchi PCM.

## Limiti

La capacità richiesta 200 ms è un parametro WASAPI, non una misura del
buffer effettivamente allocato, della RAM o della latenza audio→testo.
Un driver, un'interruzione reale o altro blocco COM può ancora causare
una discontinuità. Non vengono promesse acquisizione senza glitch o
trascrizione accurata di parlato misto. Inventario e meter del catalogo
restano congelati durante l'ascolto; non devono essere presentati come live.

Non verificati: cattura nativa, rimozione dispositivo durante ascolto,
temporizzazione reale del driver, chiamate Teams/Discord, UI, lingua mista,
accuratezza ASR, RAM/CPU e latenza. Nessun exploit o problema di sicurezza
più ampio viene dichiarato.

## Fonti primarie consultate

- [IAudioClient::Initialize](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nf-audioclient-iaudioclient-initialize): durata richiesta in unità 100 ns; periodicità zero in shared mode.
- [Loopback Recording](https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording): render endpoint e shared mode; supporto eventi da Windows 10 1703.

## Impronte dei moduli audio letti

```text
src/call_audio/capture.rs  dce1de78ccbc7daf88ef85548ac081ea86633e09995987fadad4471e7feeaa9f
src/call_audio/windows.rs  13451aaf9c00de7fa139de1294aa345f7dbc371c30aad821cf4a7fba950692e3
```

Verdetto finale nel perimetro letto: nessun rilievo concreto aperto;
idoneo a preview sperimentale dopo il gate del coordinatore. L'etichetta
diagnostica del chiamante è corretta. La prova reale e il confronto
prima/dopo appartengono al coordinatore, non a questa lettura statica.

Conferma finale del chiamante letto:

```text
src/assist.rs  c6e0f5741655a60103659f86356e28703e23eb03157a73595588a661887b8096
```
