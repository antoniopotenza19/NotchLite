# Risposta AI, errori e attesa del servizio — 0.1.29

Il generico «Richiesta non completata» nascondeva la causa: la vista lettura non mostrava lo stato completo, e un avviso audio poteva sovrascriverlo. Ora una causa AI limitata a 1024 byte resta nell’area della risposta, prima di vecchie risposte o feedback generici. È conservata dopo altri avvisi e Stop; nuovo invio accettato, risposta riuscita o nuova sessione ne aggiornano la visualizzazione.

Due fallimenti riprodotti con dati sintetici, senza call:

- Il servizio ha restituito HTTP 429 `turn_rate_limit_exceeded`, «Codex is at capacity» e `Retry-After` di 91, 84 e 67 secondi. Il client lo chiamava limite dell’abbonamento e riprovava dopo 5/15 secondi. Ora distingue la saturazione e rispetta l’attesa del servizio, senza questi tentativi prematuri.
- Una domanda lunga è fallita dopo tre richieste perché appunti intermedi utili superavano 512 byte. Il limite è ora un obiettivo di compressione nelle istruzioni; gli appunti interi sono accettati fino a 4096 byte e nuovamente suddivisi secondo il limite del protocollo, senza tagliare il testo.

La domanda sigillata e le frasi nuove restano separate. Tutti gli ingressi Rispondi, incluso Ctrl+Caps Lock, rispettano il conto alla rovescia monotono. Stop conserva il limite anche quando arriva prima della pubblicazione dell’errore finale del worker; una nuova sessione non lo aggira. Nessun invio parte automaticamente alla scadenza.

Restano i limiti di 4000 byte per prompt, 4096 byte per esito, 64 tentativi, 85 secondi per attività e otto cicli di riduzione. I limiti del servizio possono ancora impedire una risposta: il client non può garantire disponibilità o latenza di Codex.

## Verifiche

274 test superati e build release locked/offline sullo stesso sorgente congelato. Regressioni su errore persistente, contatori, UTF-8, countdown, Stop, parser Retry-After, ingressi diagnostici e appunti completi oltre il target. Revisione indipendente con due rilievi corretti e nessun ulteriore difetto concreto nel perimetro. [Gate](VALIDATION.json), [revisione](REVIEW.md).

La prova breve iniziale ha ricevuto una risposta in 12,0 secondi. La prova lunga sulla release corretta ha completato rilettura e risposta C++ in 22,6 secondi, con cinque richieste inclusa la preparazione e modello restituito `gpt-6.1-sol`. È un dato sintetico di questo scenario, non una promessa di latenza in call. [Esiti sintetici](SYNTHETIC.json).

La copia installata chiusa è stata aggiornata alla 0.1.29 con backup; impostazioni, layout e profilo Whisper conservano le impronte precedenti. Nessuna GUI normale riavviata. [Registro](INSTALLED.json).

`--call-review-check short|long` usa il vero worker finito ReviewReplyAuto con testi C++ fissi. Non accetta trascrizioni, percorsi o flag GUI aggiuntivi. La diagnostica può usare l’abbonamento e avviare il daemon previsto dal percorso AI; non parte all’avvio normale dell’app. I dettagli grezzi del protocollo sono stampati soltanto in questa modalità sintetica; il pannello usa cause classificate.

Nessun microfono, audio della call, desktop o normale GUI dell’app è stato usato nelle prove. La nuova risposta durante una call reale e l’interazione Windows rimangono da verificare. Impostazioni, layout e runtime Whisper non vengono modificati dall’aggiornamento.
