# Rispondi e nuova trascrizione — 0.1.27

Durante una sessione confermata Trascrivi + AI, la notch aperta mostra **Rispondi** al posto dell’orologio nell’intestazione. Il comando usa lo stesso percorso del pulsante nel pannello e di Ctrl+Caps Lock. Il primo clic sulla notch chiusa continua soltanto ad aprirla.

Un clic accettato sigilla l’audio ricevuto fino a quel momento e svuota immediatamente la trascrizione visibile. Gli esiti ASR relativi alla domanda sigillata completano soltanto la richiesta AI; non ricompaiono nella nuova vista. La trascrizione delle frasi successive continua mentre l’AI risponde. I tentativi di reinviare una domanda fallita conservano la nuova trascrizione.

La cronologia originale limitata resta separata dalla vista, per eliminare le sovrapposizioni audio tra segmenti. Il nuovo buffer visibile è limitato a 16 KiB UTF-8. Nessuna nuova dipendenza, processo o timer. Stop conserva il testo visibile e revoca il lavoro della sessione.

## Verifica

266 test superati e build release sullo stesso sorgente congelato, con 19 avvisi già presenti. Quattro nuove regressioni coprono risultati ASR tardivi, testo nuovo durante risposta/retry, limiti Unicode, comando senza sessione confermata e spazio dell’intestazione con tutte le schede. [Gate](VALIDATION.json).

Due fixture native nascoste del pannello call (lettura ed elaborazione) concluse con codice 0: nessuna finestra mostrata, desktop catturato, audio o AI avviati. Queste fixture non provano il nuovo pulsante Direct2D della notch. Il suo posizionamento è verificato dai test geometrici; clic Windows, DPI reale e call completa rimangono da provare.

Revisione indipendente di sorgenti, chiamanti e log: nessun difetto concreto individuato nel perimetro modificato. [Revisione](REVIEW.md). Grafo AST Graphify aggiornato localmente senza LLM.

La copia installata, chiusa dall’utente, è stata aggiornata da 0.1.26 a 0.1.27 con backup e hash verificati. Impostazioni, layout e profilo Whisper conservano le impronte precedenti. L’app non è stata riavviata. [Registro](INSTALLED.json).
