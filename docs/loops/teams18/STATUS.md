# Sorgente Teams e diagnosi audio — preview 0.1.17

Branch `agent/teams-render-fix`, base `agent/manual-call-review`.
La segnalazione è audio silenzioso per12s nonostante la voce remota udibile.
La chiamata è finita prima della prova coordinata: **causa non dimostrata e
risoluzione Teams non verificata**. I precedenti controlli dei livelli non
erano sincronizzati con parlato noto e non provano che mancasse la voce.

## Cambiamento preparato

Resta il processo audio esatto, proposto per primo. Quando la catena Windows
lo consente, il menu aggiunge **Microsoft Teams · intera app**: è una scelta
separata di un antenato Teams verificato e dei suoi processi figli. Per
cambiare occorrono Stop, selezione e nuova conferma. Nessuna commutazione
avviene per il solo silenzio o dopo Ignora del target esatto.

L'owner nativo della sessione rimane distinto dal PID acquisito. Percorso
completo degli eseguibili Teams, creationtime, parentela, limite8anelli,
cicli e handlelive impediscono di seguire PID riusati o processi estranei.
Un launcher morto sopra un Teams già verificato non entra nello scope;
un passaggio non verificabile prima del Teams impedisce l'opzione. Cambio
owner, antenato o morte di un anello invalida il target e arresta l'ascolto.

La variante cattura audio render del processo scelto+figli: può includere
contenuti riprodotti dai figli e altre attività della stessa istanza Teams.
Non isola una persona, non apre il microfono, non usa il mix globale Windows.
Le due righe con lo stesso PID e lo stesso albero hanno lo stesso filtro
PCM, pur essendo legate a sessioni native diverse. Il confronto utile è
processo esatto→antenatoTeams distinto, non il passaggio fra duplicati.

In Controlli compaiono massimi di sessione e PCM dal consenso, sulla scala
0..32768, numero pacchetti, flagSilentWindows e campioni. Il meter della
sessione viene letto nel refresh esistente (almeno ogni2s; eventi possono
anticiparlo), non nel poll20ms della cattura. Può perdere parlato breve e
non rappresenta un'identificazione della voce o un confronto rigoroso dei
volumi. I contatori e la scala aiutano a distinguere segnale segnalato dalla
sessione, PCM zero e sola attesa ASR. L'ultima diagnosi numerica rimane in
memoria dopo Stop; il nuovo consenso la cancella. Nessuna parola, contesto
AI o titolo finestra viene inserito nel riepilogo numerico.

## Verifiche svolte

- **220 test Rust passati** e release GNU sugli stessi sorgenti congelati.
- Revisione statica indipendente chiusa, nessun rilievo concreto aperto
  nel perimetro letto. [Review e impronte](REVIEW.md).
- Regressioni su parentela/percorso/handle, accesso mancante, ciclo,
  riusoPID, limiti, meter nonfinite, defaultexact e Ignora, identità chiavi,
  budget che conserva gli exact, picchi/flagSilent e conservazione dei
  contatori senza parole della call.
- Diagnostica reale **solo metadati**, senza confirm:1sessione render,
  0Teams attivi e0opzioniTree dopo la call. Nessun errore. Verificata
  uguaglianza sources=native+tree; non prova disponibilità della nuova
  opzione durante Teams né qualità della sua cattura.
- Mappa Graphify AST aggiornata,51sorgenti, nessun backendLLM/rete.

Nessuna nuova cattura PCM, registrazione, riproduzione, ASR, richiesta AI,
GUI, hotkey, condivisione schermo o misura RAM eseguita per questa patch.
Il confronto mono16k/stereo44,1k del sample Microsoft non è stato eseguito;
non è stato cambiato il formato senza prove. Il replay C++ precedente resta
storico, non un test della cattura Teams.

La copia su questo PC è stata aggiornata da0.1.13a0.1.17 soltanto quando
NotchLite era chiusa, con backup e hash verificati. Non è stato lanciato
l'eseguibile grafico. ProfiloWhisper e impostazioni hanno mantenuto le stesse
impronte. Questo dato locale non descrive installazioni di altri utenti.

[Build e dati non vocali](VALIDATION.json),
[procedura della prossima call](../../TEAMS-DIAGNOSTICS.md).
