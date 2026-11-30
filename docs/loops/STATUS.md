# Registro dei loop — 30 novembre 2026

Baseline: `e87d69f`. Il coordinatore integra in `agent/coordinator` senza
modificare il checkout principale. I raw locali restano fuori da Git.

| Loop | Passo completato | Passo successivo |
| --- | --- | --- |
| AI | Scheduler e task testuali, 181 test e build release, diagnostica sintetica | Chiudere revisione indipendente e verificare UI integrata |
| ASR | 75 replay pubblici, quattro alternative scartate, timer limitato | Build integrata e revisione indipendente |
| Funzioni | Contratto condiviso per riepilogo, traduzione e contesto | Completare UI, file e cancellazione, poi test e review |

La misura sintetica AI ha prodotto testo in 4828 ms, dei quali 2555 ms di
preparazione e 2249 ms per il campione. Stop durante una seconda richiesta
ha impiegato 73 ms e il server ha confermato la cancellazione. Il modello
restituito era `gpt-6.1-sol`, senza fissarlo nel codice. Il confronto ha
osservato un intervallo fra inizio prima e seconda richiesta di 10,010 s
nella baseline e 2,296 s nel candidato. Sono due esecuzioni sequenziali,
una per build; non provano una riduzione stabile della latenza del modello.
[Record sintetico](validation/AI-CHECK.json).

Il miglior profilo ASR nel confronto conserva cap 6 s e pausa 600 ms:
7 modifiche su 200 parole di riferimento, compresi i tre clip degradati.
Le finestre più corte aumentano gli errori e avviano più processi. Il nuovo
timer misura invio→esito, non l'accumulo del parlato prima dell'invio.
[Protocollo, campione e limiti](asr/REPORT.md).

Nessuna call reale, microfono, riproduzione audio o desktop è stato usato.
L'accuratezza Teams/Discord, la latenza audio→risposta e la resa visiva reale
restano prove distinte. Non esiste un cron che sviluppa mentre la chat è
inattiva: il registro conserva il punto di ripresa dei loop coordinati.
