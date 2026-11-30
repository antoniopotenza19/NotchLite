# Revisione indipendente — lingua della call e risposte inglesi

Stato: lettura statica del selettore nativo `0648c27` e del backend congelato
`615568f` completata. Nessun difetto concreto
individuato nel perimetro letto. Metodo: AGENTS e Ponytail Review del
repository. Il revisore non esegue test, cargo, runtime, API, audio o desktop
e modifica soltanto questo rapporto.

## Comportamento e confini verificati

La scelta Profilo/IT/EN/Auto è un enum del chiamante fidato. Profilo lascia
la lingua della configurazione scoperta; le altre scelte sovrascrivono solo
la copia della nuova sessione con `it`, `en` o `auto`, prima di `monitor.confirm`.
Non viene scritto `runtime.json`. Il profilo effettivo viene congelato nella
sessione STT e passato a Coach: italiano usa Reply, inglese ReplyEnglish,
auto o altra lingua del profilo usa ReplyAuto. La scelta resta in memoria
fra Stop e riavvio della sessione; una nuova istanza parte da Profilo.

Sono stati cercati tutti i confronti di TextTask con Reply e i chiamanti
di Coach. Le condizioni produttive usano `is_reply` per i tre modi:
limiti di input/tail, scheduler, submit multipli, gestione del testo vuoto,
polling quota, status, errori non testuali e separazione dai task finiti.
EN/Auto non acquisiscono la deadline di85 secondi o il vincolo a un solo
submit dei task di traduzione/riepilogo. I prompt inglesi chiedono risposte
in inglese; Auto segue la lingua della domanda recente. Sono istruzioni al
modello, non una certificazione del contenuto prodotto.

Restano invariati budget di4.000 byte dopo JSON/UTF-8, contesto completo
accettato e preflight, coda coalescente, backoff, vincoli di sequenza e Stop.
Seed e bootstrap contengono soltanto istruzioni statiche. Provider/account
verificati e canale sample text-only restano gli stessi; i dati della call
non vengono trasformati in azioni o strumenti.

## Pannello nativo

La lingua occupa parte della riga sorgente, senza aggiungere una riga al
modulo. Le nuove geometrie mantengono separazione e larghezza minima nei
test puri a300×480 DIP e DPI multipli. La lista sorgenti può aprirsi più
larga della sua porzione chiusa. Non sono state misurate leggibilità o
interazioni native.

Il cambio lingua è disabilitato durante ascolto o task testuale; notifiche
nascoste/busy e indici sconosciuti sono respinti. Anche il coordinatore
rifiuta la selezione mentre una sessione è attiva. La conferma legge di
nuovo **entrambi** gli indici delle combo native, evitando di avviare una
sorgente o lingua obsolete se il refresh della vista non è ancora arrivato.
L'indice deve riferirsi ai candidati della stessa vista e alla tabella di
quattro lingue. Stop rimuove anche una selezione lingua in coda; non si
riavvia automaticamente una cattura per applicare il cambio.

## Diagnostico sintetico e limiti

`--call-cpp-check` viene instradato prima della GUI. Ammette soltanto quel
singolo argomento: nessun file o testo esterno. Il worker inglese riceve tre
domande C++ fisse con sequenze distinte, attende ciascuna risposta e Stop
revoca e ripulisce lo stato. Il record dichiara che la correttezza tecnica
non è certificata automaticamente. Il revisore ha letto questo percorso,
senza eseguirlo o giudicare risposte non ancora disponibili.

I test aggiunti sono stati letti come sorgenti, non eseguiti dal revisore:
opzioni ammesse, guardie busy/nascosto, indici della conferma rapida,
geometria, selezione locale, politiche dei tre Reply, limite prompt e
parsing del diagnostico. Le prove dell'integratore devono riportare la
build congelata e il loro scenario. Nessuna call reale, cattura inglese,
precisione ASR, tastiera, condivisione schermo o latenza audio→risposta è
verificata da questa lettura.

## Snapshot del freeze letto

Il revisore ha ricalcolato le impronte dopo il commit: nessuna differenza
rispetto ai file letti. Suite Rust, release e prova sintetica inglese sono
in carico all'integratore; non vengono dichiarate eseguite in questo record.
Un eventuale successivo cambio versione Cargo è distinto dal comportamento
letto qui.

| File | SHA-256 |
| --- | --- |
| `src/assist.rs` | `2b62b3ef1f4dc81171ddf1e9cefbd28bc2bed18276ba79ac3e5abaa1536978a6` |
| `src/assist_overlay.rs` | `ff68a4ef25c8d359b8b567e629fe591a55d1e6dbb7d084ffe25c1afff2be7960` |
| `src/assist_layout.rs` | `30cf9dc060ca6c82f64164ab35f79fb8bad50155983b634f34a02db8d8e5352d` |
| `src/call_ai.rs` | `2c734e42ae8d223306e24350e5ba30740b61abd47af2efca3d67a79ba843a427` |
| `src/call_coach.rs` | `843dfcc8576704123ba77116326deb1a828748712ca290441bc607026f5f9252` |
| `src/call_session.rs` | `913c93baf77855d5363ec45a44c1967a513f82842ea144999b5d8af75714b203` |

Verdetto: nessun rilievo da correggere nel perimetro statico assegnato;
idoneo al gate di integrazione. Conservare i limiti di GUI/call reale e
distinguere le risposte C++ sintetiche da una validazione tecnica generale.

## Follow-up `f5d02b0`

Letto il piccolo aggiornamento a `src/call_ai.rs`: il prompt inglese chiede
di rispondere soltanto all'ultima domanda/richiesta e tratta testo precedente
e contesto come sfondo; indica30–50 parole come obiettivo, sempre al massimo
due frasi. La dimensione effettiva del prompt continua a usare il planner
di4.000 byte e il medesimo controllo sincrono del contesto.

Il diagnostico accumula le tre domande sintetiche con separatori newline e
invia sequenze crescenti, analogamente alla trascrizione cumulativa di Coach;
il worker continua ad applicare la finestra recente. L'input resta breve e
interamente compilato, senza argomenti per file o testo esterno. Il record
aggiunge `cumulativeTranscript=true`. Non cambiano routing, lifecycle,
provider, Stop o capacità del trasporto. Nessun nuovo rilievo concreto.

SHA-256 ricalcolato di `src/call_ai.rs` dopo il follow-up:
`aa6eed6ab683f92794cb3c9b6110071a0e3dc11f7ce1206bffb6f5e7dfb98044`.
Questa impronta sostituisce quella precedente per il solo file. Le prove
runtime sulle domande separate precedono il follow-up: l'integratore deve
registrare la nuova build e il diagnostico cumulativo separatamente. Il
revisore non ha eseguito né l'una né l'altro.
