# Revisione indipendente — affidabilità AI

Revisore distinto dall’autore, metodo Ponytail Review del repository; letti diff e chiamanti di assist, call_ai, call_session, overlay e trasporto. Nessun comando audio, AI, rete, desktop o build eseguito dal revisore.

Rilievi corretti:

- Stop poteva scartare Retry-After ricevuto prima dell’errore finale del worker. La lettura avviene dopo worker.stop, conservando tutti gli aggiornamenti precedenti alla revoca.
- Il parser accettava prefissi numerici in valori malformati. Ora richiede l’intero valore numerico, quote e delimitatori validi; rigetta suffissi, decimali, quote doppie, overflow e attese fuori dall’intervallo 1–86400 secondi.

Verificati errore visibile, conservazione del testo successivo, countdown anche senza vecchio errore, assenza di invio alla scadenza, guardie dei diagnostici e riduzione degli appunti sopra 512 byte. Restano attivi i limiti complessivi e non è stata introdotta una troncatura silenziosa.

Esito finale: nessun ulteriore difetto concreto individuato nel perimetro. Log final3: 274 test superati, release 31,90 secondi, 19 avvisi già presenti. L’esito reale del servizio e una call utente non sono stati verificati dal revisore.
