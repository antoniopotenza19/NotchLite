# Revisione indipendente — scheduler AI e operazioni testuali

Checkpoint iniziale: **correggere il rilievo 1 prima del rilascio**. Lettura dei
commit AI `3eab656` e `0e7b6c1`, integrati come `e853c12` e `19f8a73`;
la successiva integrazione feature introduce i chiamanti `start_text_task`.
Metodo: AGENTS, sviluppo e Ponytail Review del repository. Il revisore
legge codice, chiamanti e prove; non esegue cargo, runtime, API, acquisizione
o desktop. La mappa precedente è solo orientamento finché gli hash del
worktree integrato non sono aggiornati.

## Cosa cambia

Il ramo sostituisce il ritardo fisso di dieci secondi con una coda limitata,
risveglio Condvar e cadenza di due/quattro secondi. Aggiunge retry limitati,
protezioni dopo Stop, task espliciti di traduzione/riepilogo e un canale di
trasporto con budget maggiore per `thread/sample`.

## Da correggere

1. **Il budget accettato supera il limite del server verificato (P1).**
   In `src/call_ai.rs`, `TextTask::input` accetta 16.384 byte per il riepilogo,
   2.500 per la traduzione e contesto di 2.048 byte. `sample_prompt` li conserva
   integralmente e il nuovo `send_text_sample` consente fino a 131.072 byte
   sul wire. Tuttavia il server esattamente verificato impone **4.000 byte
   all'intero prompt**, prima della generazione: [sorgente ufficiale fissato,
   MAX_PROMPT_BYTES e generate_sample](https://github.com/openai/codex/blob/ad9d659a8491fc5169a00dcf7b7e6ca8a87adf69/codex-rs/app-server/src/thread_sample.rs).
   Il riscontro locale è `work/iteration-11/openai-reference/thread_sample.rs`,
   righe 59 e 89–93.

   Caso raggiungibile: il pulsante riepilogo passa una trascrizione da
   8.000 byte a `Worker::start_task`/`submit`; il worker avvia il seed ma il
   campione viene sempre rifiutato. Anche una risposta con 2.500 byte di
   trascrizione e 2.048 di contesto supera il limite, senza contare istruzioni
   ed escaping JSON. La nuova traduzione accettata può superarlo per lo stesso
   motivo. La precedente limitazione del prompt è stata rimossa, quindi il
   problema comprende la call automatica e non soltanto la nuova recap.

   Correzione: rispettare 4.000 byte UTF-8 **dopo** serializzazione JSON e
   istruzioni; segmentare/ridurre i task lunghi nel medesimo percorso sicuro,
   con risultato legato al task e cancellazione invariata. Per Reply applicare
   un budget dinamico dichiarato che conservi il contesto accettato o rifiuti
   esplicitamente un contesto incompatibile prima di avviare il servizio.
   I nuovi test devono imporre il limite del server sui prompt effettivi,
   inclusi escaping e contesto massimo. Un limite WebSocket più alto non
   risolve questo vincolo e non è necessario per un singolo campione valido.

   Senza correzione, input ammessi dall'interfaccia falliscono sistematicamente
   con un errore generico di protocollo dopo l'avvio. I test in memoria del
   wire e il diagnostico sintetico breve non coprono il caso.

## Confini già letti

La coda coalescente conserva un solo input pendente; i numeri di sequenza
evitano replay di input già presi. Il backoff è monotono e un nuovo segmento
non lo azzera. La Condvar usa lo stesso mutex di submit e Stop. La pubblicazione
di risultati/errori successivi a Stop è protetta dal controllo sotto mutex;
l'unica eccezione esplicita è la conferma della cancellazione durante cleanup.
Il worker continua a pubblicare il risultato completato mentre arriva nuovo
testo, evitando la starvation di parlato continuo.

Il task è un enum scelto dal chiamante, non dal testo. Restano provider OpenAI
verificato, accesso ChatGPT, seed statico, input non fidato solo nel sample,
ambienti vuoti e rifiuto di richieste di azioni esterne. La modifica non
dimostra ulteriori garanzie del server rispetto alla precedente verifica
dell'intercettazione text-only.

## Prove lette e limiti

L'integratore riferisce 181 test passati nel ramo AI e release compilata.
La diagnostica sintetica breve riuscita misura preparazione2.555 ms,
prima risposta4.828 ms e Stop73 ms con cancellazione confermata e dati
logici ripuliti. Sono prove dell'integratore, non esecuzioni del revisore;
non provano input lunghi, call reale o ritardo audio→pannello. Nessuna nuova
misura RAM è verificata in questo checkpoint.

Verdetto iniziale: correggere 1, poi rivedere algoritmo di segmentazione,
budget e vita del task nell'integrazione feature. Non dichiarare il ramo
completo sulla base dei diagnostici brevi.

## Seconda lettura — correzione del P1

Il rilievo 1 è **chiuso nella revisione statica** del commit autore
`75df9f9`, integrato come `1a70988`. È stato letto anche il successivo
`45c6b8f`: istruzioni dei task più precise, preferenza per fine frase/newline
e controllo dei wrapper JSON nella sola diagnostica sintetica. La versione
effettivamente compilata nelle prove finali va registrata separatamente.

- Ogni prompt è dimensionato dopo istruzioni e JSON, nel limite di 4.000
  byte UTF-8. Il trasporto torna a 32.768 byte per RPC e buffer65.536; il
  sender dedicato controlla il prompt decodificato e lo schema text-only.
- Il contesto viene controllato **prima** di avviare il worker: massimo
  2.048 byte e spazio sufficiente per un intermedio pulito da 512 byte anche
  dopo escaping. Il normale contesto massimo entra; un valore molto espanso
  viene rifiutato con spiegazione, senza tagliarlo. Gli intermedi puliti
  possono espandersi al massimo di due byte JSON per byte, come nella riserva
  di virgolette usata dal controllo.
- Reply mantiene il contesto intero e riduce dinamicamente la finestra più
  recente di trascrizione. Il limite iniziale di 2.500 byte è un massimo,
  non una promessa della porzione effettivamente inviata.
- I chunk di traduzione contengono in ordine tutti i byte accettati, con
  confini UTF-8. La preferenza per frase/whitespace accorcia solo la parte
  corrente: il resto viene elaborato nella successiva. Ogni richiesta riceve
  il contesto completo. La traduzione viene pubblicata solo al completamento
  di tutte le parti e rifiutata se supera complessivamente 4.096 byte.
- Il riepilogo invia l'intera sorgente nei map, poi riduce gli appunti quando
  necessario e include il contesto intero nella sintesi finale. Gli intermedi
  oltre 512 byte e il risultato oltre 4.096 falliscono esplicitamente; non
  vengono troncati o pubblicati come risultato completo. Il numero massimo
  di round è otto. Si tratta di compressione tramite modello: la copertura
  dei byte inviati non garantisce che il riepilogo conservi ogni fatto.
- Il budget globale è 64 **tentativi sample**, retry inclusi; il bootstrap
  statico è aggiuntivo. La deadline di lavoro è 85 secondi dalla creazione
  del worker. Le RPC normali usano il minimo fra timeout locale e deadline;
  attese, bootstrap, confini dei chunk e retry ricontrollano Stop/deadline.
  Il cleanup è separato: fino a0,3s cancel,0,2s interrupt e0,3s archive,
  oltre a eventuali tempi del sistema nel rilascio del trasporto. Non è
  corretto chiamare85s un limite totale garantito del processo. Il controller
  ha90s e Stop mantiene l'attesa UI limitata a900ms.
- I risultati intermedi restano locali al worker. La pubblicazione finale
  ricontrolla attività e Stop; il controller verifica epoch/sequence prima
  di mostrarla. Cancel, cambio task e avvio call revocano il task precedente.
  Il backoff resta cancellabile e non viene aggirato dall'arrivo di testo.
  Non sono cambiati seed statico, provider verificato, intercettazione
  text-only, ambienti vuoti o divieto di azioni da dati non fidati.

I nuovi test letti verificano confine4.000, escaping, ricomposizione esatta
dei chunk, contesto massimo, riduzione, overflow, budget, deadline e Stop.
Il revisore **non li ha eseguiti**. Le prove finali con riepilogo sintetico
oltre4.000 byte e traduzioni devono seguire la build congelata; la vecchia
prova breve non viene riutilizzata come dimostrazione di questa correzione.

### Impronte della seconda lettura

| Sorgente | SHA-256 |
| --- | --- |
| `src/call_ai.rs`, coordinator `1a70988` | `05da5b67bb8e3d27d78cdfbb65f680f1111a0091f74071d9bc61dff681bd7a4d` |
| `src/call_ai.rs`, autore `45c6b8f` | `092a734c94027684b45ac62bba9a4db603f997b5178a86aba1b4482b50a678e3` |
| `src/codex_bridge/transport.rs`, entrambi | `ec6fca8ce9d56e7b3b6badff1dae38bb7ed226a7985c646100d13e1faabb6873` |
| `src/call_coach.rs`, entrambi | `a22f48cceaf45cfbaa830d4bc4cae899213c6789472477546fa0612bfcf88575` |

Verdetto della seconda lettura: nessun rilievo concreto aperto nel fix;
rilievo1 corretto. Idoneo all'integrazione con gate build/test e diagnostiche
lunghe registrati sull'ultima versione. Non sono verificati call reale,
semantica di traduzioni generiche, resa UI o tempi audio→risposta.
