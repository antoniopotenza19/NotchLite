# Loop di sviluppo coordinati

La prima priorità è ridurre il tempo fra una frase della call e un testo o
un suggerimento utile, conservando qualità, consenso e risorse limitate.
La seconda è aggiungere riepilogo, traduzione testuale e contesto da file.

## Branch e responsabilità

| Branch | Responsabilità | Verifica principale |
| --- | --- | --- |
| `agent/asr-realtime` | Segmentazione e inferenza locale | Stesso parlato pubblico italiano, errori di parola, tempo al primo testo, code e risorse |
| `agent/ai-response` | Scheduling, risposta testuale e tipi di richiesta | Burst, risultati tardivi, cancellazione, limiti e diagnostica sintetica |
| `agent/reel-features` | UI e controlli per riepilogo, traduzione, appunto | Stato, consenso, file UTF-8, limiti, DPI e cancellazione |
| `agent/coordinator` | Integrazione, verifica e documentazione | Build e test sull'insieme, revisione indipendente, PR verificabile |

Ogni ramo ha un worktree separato. Il checkout principale resta disponibile
senza ricevere modifiche sperimentali. Un agente non modifica il lavoro
altrui o un branch assegnato a un altro agente.

## Un ciclo completo

1. Registrare baseline, problema osservabile e ipotesi circoscritta.
2. Proporre una modifica nel solo worktree assegnato.
3. Eseguire controlli pertinenti; confrontare le stesse fixture quando si
   fanno affermazioni di velocità o accuratezza.
4. Conservare risultati e regressioni: un candidato più rapido ma peggiore
   nel riconoscimento non viene promosso soltanto perché è più rapido.
5. Passare una revisione indipendente; correggere i rilievi concreti.
6. Committare un risultato completo. Il coordinatore integra i commit,
   ripete i controlli sulle modifiche combinate e aggiorna il registro.
7. Proseguire sul prossimo passo autorizzato. Una prova che richiede una
   call reale, un accesso assente o una nuova spesa resta esplicitamente
   separata dal lavoro eseguibile senza intervento dell'utente.

Non si ripetono test immutati per simulare attività. Non si dichiara un
ottimo globale: si riportano il miglior candidato misurato e i limiti del
campione. Non si avviano cron, daemon o nuove automazioni temporizzate per
questo sviluppo. I loop sono eseguiti dal coordinatore e dagli agenti nella
chat attiva, con commit e registro riprendibili.

## Vincoli del prodotto

- Nessun ascolto parte dal rilevamento della call o dall'apertura del pannello.
- Stop revoca audio, richieste e risultati tardivi; un task solo testuale non
  deve far apparire l'indicatore di ascolto come attivo.
- Contenuto della call e dei documenti è dato non fidato, mai autorizzazione
  a usare strumenti, approvare operazioni o eseguire istruzioni.
- I task passano solo testo al servizio configurato; non si aggiungono API
  audio, provider, chiavi o modelli residenti per le tre funzioni nuove.
- L'inferenza GPU conserva il runtime e i pesi fissati, il controllo effettivo
  dell'offload e la disattivazione esplicita della Flash Attention.
- UI Win32 e grafite/glass restano native. Niente I/O nei callback di disegno,
  worker inattivi aggiuntivi o dipendenze di UI web.

## Evidenze

I dati grezzi di prove locali, percorsi, account e contenuti di call non
appartengono al repository pubblico. I report pubblici contengono solo
fixture sintetiche/pubbliche, aggregati, hash e limiti di copertura.
I sorgenti vengono confrontati prima e dopo la compilazione. Il grafo AST
è aggiornato dopo il freeze dei sorgenti integrati; i suoi hash di byte
possono differire fra checkout LF e CRLF, quindi non viene spacciato per
una verifica valida quando gli hash non coincidono.

La verifica locale di base è `tools/Invoke-LoopValidation.ps1`; la CI Windows
del repository resta un controllo distinto. Un test puro o una richiesta
DWM accettata non dimostrano una call Teams o la resa visiva del pannello.
