# Registro dei loop â€” 30 novembre 2026

Stato corrente: preview 0.1.21 su `agent/panel-interaction-polish`, con timer di riduzione, annullamento dei gesti e selezione del testo live corretti. [Registro e limiti attuali](polish22/STATUS.md). I dati seguenti conservano il ciclo originario 0.1.14.

Il primo ciclo Ã¨ completato nel branch `agent/coordinator`, preview 0.1.14.
Il checkout principale e la preview installata 0.1.13 restano invariati.
I raw locali e le clip restano fuori da Git. Nessun cron continua lo sviluppo
quando la chat Ã¨ inattiva; questo registro conserva un punto riprendibile.

| Loop | Risultato | Stato |
| --- | --- | --- |
| `agent/asr-realtime` |75 replay; quattro finestre piÃ¹ corte scartate perchÃ© peggiorano gli errori; timer e contatori limitati | Revisione indipendente chiusa, integrato |
| `agent/ai-response` | Cadenza 2/4 s, input coalescenti, quota/Stop, prompt<=4000, task lunghi segmentati | Revisione indipendente chiusa, quattro diagnostiche effettive passate |
| `agent/reel-features` | Riepilogo, traduzione IT/EN, contesto locale, export; ripristino contesto e file corretti | Revisione indipendente chiusa, integrato |
| `agent/coordinator` |199 test, release, mappa 51 sorgenti con hash corrispondenti | Pacchetto e PR d'integrazione; CI Windows distinta |

## Risultati verificati

La build finale ha restituito un primo suggerimento sintetico in 5071 ms,
compresi 2692 ms di preparazione e 2368 ms del campione. Stop durante una seconda
richiesta ha impiegato 72 ms e il server ha confermato la cancellazione.
Il riepilogo sintetico oltre 4000 byte ha impiegato 10734 ms fino al testo,
con quattro richieste incluso il bootstrap. Traduzioni IT/EN:8083/6643 ms,
con testo corretto per le frasi fisse e senza wrapper tecnico.
Il modello osservato era `gpt-6.1-sol`; segue il server e non Ã¨ fissato.
Sono singole prove sequenziali, non distribuzioni o misure di call reali.

La politica di scheduling riduce l'intervallo minimo fra richieste da 10 s
a 2 s per una probabile domanda o 4 s per altro testo, con una richiesta attiva.
Il precedente confronto sintetico aveva osservato 10,010 s fra avvii nella
baseline e 2,296 s nel primo candidato. Bootstrap e generazione restano
variabili; non si promette una risposta completa entro 2 s.

La RAM del solo processo headless nelle quattro diagnostiche ha avuto
picco working set 10,117â€“10,195 MiB e massimo private campionato 1,945â€“2,656 MiB.
Queste misure escludono GUI, proxy/daemon Codex, Whisper e GPU. Non sono
la RAM dell'app completa in ascolto. Nessuna nuova dipendenza o worker
inattivo permanente Ã¨ stato aggiunto per i tre strumenti testuali.
[Record finale, hash e limiti](validation/INTEGRATION.json).

Il migliore profilo ASR nel confronto conserva cap 6 s e pausa 600 ms:
7 modifiche su 200 parole, compresi i tre clip degradati. Le finestre piÃ¹
corte aumentano gli errori e avviano piÃ¹ processi. Il timer invioâ†’esito
esclude l'accumulo del parlato. [Protocollo e campione](asr/REPORT.md).

## Correzioni emerse nei cicli

La revisione ha trovato il limite server 4000 byte: il maggiore budget
WebSocket iniziale non bastava. Il fix mantiene l'intero contesto accettato,
usa una finestra recente adattiva per Reply e segmenta traduzioni/riepiloghi.
Ogni prompt effettivo Ã¨ verificato. I task hanno 85 s di lavoro, massimo 64
tentativi sample compresi retry e cleanup separato; possono terminare con
un errore esplicito, senza pubblicare un risultato parziale.

La prima prova lunga aveva ancora traduzioni con JSON e un riepilogo che
interpretava un confine tecnico come frase troncata. I prompt ora distinguono
valore da tradurre, contesto e tagli software; il chunker preferisce fine frase.
Le prove ripetute sulla build finale hanno corretto quei casi. Non garantiscono
la semantica di qualsiasi conversazione. Sono stati risolti anche l'accesso
al figlio prima del controllo reparse del padre e la perdita del contesto
alla riattivazione del pannello. I report indipendenti conservano i rilievi.

## Ripresa del lavoro

Usare worktree/ownership e gate in [README](README.md) e `team/loops.json`.
Partire dagli hash nel record finale; gli hash possono cambiare con LF/CRLF
in un altro checkout. Prima di un nuovo miglioramento registrare un problema
misurabile, confrontare le stesse fixture e promuovere solo dopo review e test.

Restano prove distinte, che richiedono il contesto d'uso: call reale Teams/
Discord, ritardo audioâ†’testoâ†’risposta, dialoghi e leggibilitÃ /focus nativi,
risorse complete con trascrittore e GPU. Questo ciclo non ha usato desktop,
microfono, call reali o riproduzione audio e non dichiara un ottimo globale.
