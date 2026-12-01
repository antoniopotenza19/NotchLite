# Audio dall'uscita scelta — preview 0.1.18

Branch `agent/output-audio-capture`, base `agent/teams-render-fix`.
La richiesta del1dicembre2026 sceglie esplicitamente l'audio di un'uscita
come cuffie/altoparlanti, includendo il mix delle applicazioni su quel
singolo dispositivo. È una nuova sorgente volontaria, non un fallback
automatico quando un processo Teams non produce campioni.

## Uso

Apri il pannello Call assistant, **Controlli**, scegli **Uscita audio · nome**
nel menu della sorgente, poi conferma **Trascrivi** o **Trascrivi + AI**.
Le uscite compaiono anche senza Teams o altre sessioni app. Il dispositivo
non viene scelto automaticamente e non attiva da solo una possibile call.
Il microfono non viene aperto; ogni altro suono riprodotto su quella uscita
può entrare nella trascrizione, compresa propria voce riprodotta/eco.
Non c'è separazione dei parlanti.

La scelta è fissata all'ID esatto. Rinominare o cambiare il predefinito
Windows non ridirige lo stream. Rimozione/errore/Stop interrompono la cattura
e richiedono una nuova scelta/conferma; nessun dispositivo viene sostituito
implicitamente. NotchLite non modifica il routing o il volume di Windows
né l'uscita configurata dentro Teams. Per una call, scegli l'uscita su cui
la sua voce viene effettivamente riprodotta.

La modalità AI rimane manuale: **Rispondi** o **Ctrl+Caps Lock** sigilla la
domanda, ne attende l'ASR e chiede rilettura+risposta, mentre le nuove frasi
continuano per il prossimo invio. Stop revoca entrambe le parti.

## Implementazione

Il catalogo legge solo endpoint **eRender attivi**, nome e indicatori
predefinita/comunicazioni. ID, direzione e stato vengono ricontrollati
prima di Activate<IAudioClient>. Il backend usa il loopback WASAPI in
sharedmode sul dispositivo esatto, con PCM16mono16k richiesto e conversione
Windows; condivide code limitate, contatori, controlli generazione e Stop
con la cattura di processo già esistente. Nessun input microphone viene
attivato. Eventi/errore della catalogazione app non nascondono l'uscita;
registrazioni native vengono ripulite e ritentate nel refresh esistente.

## Prove effettuate

- **226 test Rust passati** e release GNU sugli stessi sorgenti congelati.
- Revisione statica indipendente chiusa: ID/consenso, eRender prima del
  client, nessun cambio automatico, Stop, buffer e leggibilità scope.
  Corrette ripresa dopo errore transitorio del manager e scope con nomi
  lunghi. [Review e impronte](REVIEW.md).
- Catalogazione reale:7output e1sessione app,8sorgenti selezionabili,
  senza Teams attivo. Nessuna cattura durante la lista. Etichette e ID
  locali restano fuori da Git.
- ID inesistente respinto prima di confirm; nessuna uscita implicita né
  acquisizione avviata nel test negativo.
- **Prova sul dispositivo scelto dall'utente,12secondi**: ascolto avviato,
 1198pacchetti,191649campioni, picco3977/32768,0pacchetti flagSilent,
  12016ms, nessun errore. PCM letto e subito scartato: nessun file audio,
  ASR, richiesta AI, GUI o desktop. [Contatori sanificati](OUTPUT-LEVEL.json).
  Questa prova dimostra l'arrivo di PCM non silenzioso dalla sorgente
  scelta, non riconoscimento di parole o risoluzione di una call Teams.
- Mappa Graphify AST aggiornata localmente,51sorgenti; niente backendLLM.

Cuffie, conversazione Teams, trascrizione end-to-end da questa uscita,
risposta AI live, GUI/hotkey e RAM attuale restano da verificare. Il replay
C++ precedente riguarda il suo freeze e resta storico. Nessun benchmark
nuovo di CPU/memoria o promessa di latenza del parlato.

Su questo PC la copia chiusa è stata aggiornata17→18 con backup e hash
verificati. ProfiloWhisper e impostazioni hanno mantenuto le stesse
impronte; la GUI non è stata lanciata. La prova dei livelli ha usato il
binario identico a quello installato.

## CLI per prove esplicite

`--call-output-list` restituisce ID/nome esatti, solo metadati.
`--call-output-check --output-id ID --seconds N` acquisisce deliberatamente
quella uscita per2..30secondi (default10), scartando PCM e mantenendo solo
contatori. Non richiede o invoca il modello ASR/serverAI. Usare argomenti
strutturati con subprocess/shell=False; gli ID non vanno interpolati in
comandi shell. ID mancante/duplicato, durata fuori limite o uscita assente
producono errore senza fallback. Non pubblicare ID o nomi personalizzati.

[Build e dati](VALIDATION.json), [guida utente](../../CALL-ASSISTANT.md),
[percorso Teams precedente](../../TEAMS-DIAGNOSTICS.md).

Fonti API: [loopback render Microsoft](https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording),
[Initialize e conversione condivisa](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nf-audioclient-iaudioclient-initialize).
