# Trascrizione continua, risposta su richiesta — 0.1.16

Aggiornamento successivo: la scorciatoia corrente è **Ctrl+Caps Lock**,
con il pulsante **Rispondi** come alternativa mouse. [Verifica](HOTKEY.md).
Il record seguente descrive il freeze originale con Ctrl+Alt+Spazio.

Branch `agent/manual-call-review`, base `agent/cpp-call-ready` (0.1.15).
L'app installata e il profilo Whisper non sono stati sostituiti.

## Uso

In Controlli scegli l'app della call, la lingua (**EN · English** per la
call C++) e conferma **Trascrivi + AI**. L'app trascrive in locale senza
richiedere automaticamente una risposta. **Rispondi** o **Ctrl+Alt+Spazio**
sigilla il materiale già ricevuto. Completa prima l'ASR di quella porzione,
poi chiede una rilettura prudente della domanda e una risposta breve.
La trascrizione originale resta visibile. Le nuove frasi continuano a
essere trascritte per la richiesta seguente, anche mentre l'AI lavora.

Una richiesta alla volta: invii ripetuti durante l'elaborazione sono
ignorati. Un errore consente una nuova azione esplicita sulla stessa
domanda sigillata; non incorpora di nascosto le frasi successive.
**Stop** ferma audio, ASR e richiesta AI. Non è il comando di invio.

Il tasto è registrato solo con pannello visibile e ascolto AI confermato;
minimizzazione, occultamento o Stop lo ritirano. Una collisione mostra un
avviso e lascia disponibile Rispondi. Non ci sono hook globali o nuovi
thread per la scorciatoia. Non è stata azionata su Windows in questa prova.

## Audio e confine

Si acquisisce l'uscita del processo scelto e dei figli tramite la cattura
già esistente, senza aprire il microfono e senza ripiegare sull'intero
sistema. Se la stessa app riproduce la propria voce, un test microfono o
un ritorno remoto, quel suono può essere incluso: non c'è separazione dei
parlanti. La barriera include i campioni già consegnati ad AudioMonitor
quando il comando viene gestito; non garantisce l'istante fisico del tasto
per campioni ancora nel buffer Windows/hardware.

La coda ASR ora ha un solo segmento in volo e fino a quattro segmenti
attendenti, senza sostituzione dei pending o degli esiti. Il taglio manuale
conserva il parlato breve e non invia sola sovrapposizione. Coda piena o
perdita di ordine interrompono l'ascolto con errore, evitando una domanda
incompleta presentata come completa. La domanda è limitata a 16 KiB e 256
unità; il superamento richiede Stop e nuova sessione, senza troncamento
silenzioso per l'AI. L'attesa ASR ha limite 45 s, il task AI 85 s più pulizia
limitata. Testo lungo può richiedere più campioni e quota aggiuntiva.

## Verifica effettuata

- 212 test Rust passati; build release GNU riuscita sugli stessi sorgenti.
- Revisione indipendente: un P2 corretto (tasto prima del tick della
  sessione), nessun rilievo concreto rimasto nel perimetro letto.
- Replay file-only con i moduli Session/STT/AI reali e due WAV sintetici
  inglesi già usati nel confronto precedente, senza endpoint audio/GUI.
  Il secondo WAV arriva dopo il primo tasto simulato e rimane escluso
  dalla prima domanda; viene riconosciuto e inviato nel secondo batch.
- Entrambe le risposte mostrano Question reviewed / Suggested answer.
  La prima ripristina unique_ptr/shared_ptr/make_unique e spiega proprietà
  esclusiva/condivisa; la seconda precisa che std::move è un cast e non
  sposta da solo risorse. Il codice generato non viene eseguito.
- Modello osservato: **gpt-6.1-sol**, server Codex con abbonamento ChatGPT.
  Ogni task ha due richieste (preparazione inclusa). Tempo dalla creazione
  del worker al risultato e Stop: **8,453 s** e **8,612 s**, esclusa l'attesa
  ASR precedente. È una misura sintetica, non una garanzia di latenza live.
- Memoria locale dei risultati worker svuotata dopo Stop. Trascrizione
  originale delle due domande conservata. Graphify AST aggiornato.

Non sono stati provati cattura Teams/Discord, microfono, GUI, registrazione
reale della hotkey o condivisione schermo. Il problema Teams segnalato resta
aperto; questo replay non lo dimostra risolto. Nessuna nuova misura RAM/CPU
né modifica del runtime o delle preferenze dell'utente.

[Prove grezze sintetiche](REPLAY.json), [build e impronte](VALIDATION.json),
[revisione indipendente](REVIEW.md), [attivazione call C++](../../CPP-CALL.md).

Per ripetere il replay da sorgente su Windows, con profilo ASR già
configurato e due WAV locali PCM mono 16 kHz, ciascuno entro otto secondi:

```powershell
cargo build --release --locked --example manual_review_replay
.\target\release\examples\manual_review_replay.exe C:\fixture\question-one.wav C:\fixture\question-two.wav
# Aggiungere --with-ai invoca il provider e consuma la quota configurata.
```

Senza --with-ai il replay esercita soltanto ASR/barriera/ack. Il tasto è
simulato; l'esempio non apre AudioMonitor né acquisisce audio.
