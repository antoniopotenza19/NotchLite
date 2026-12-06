# Precisione, latenza e bordo — 0.1.32

6 dicembre 2026. Branch `agent/precision-latency-border32`, sopra `agent/reel-improvements-31-34`. [Numeri e risultati sintetici](EVIDENCE.json), [correzioni riutilizzabili con esempi e prove](MEMORY.json).

## Bordo grafite

Rimosso il tratto GDI esterno RGB(73,81,91), accanto al corpo RGB(20,23,27). La cornice classica nonclient non ridisegna il bordo nella call grafite; la richiesta DWM di cornice scura è indipendente dalla disponibilità del backdrop. `WS_THICKFRAME`, hit test, trascinamento, ridimensionamento e contrasto elevato restano preservati.

Quindici render nativi nascosti verificano anche le due file di pixel interni al perimetro: nella fixture compatta, 3496 campioni sono identici al corpo, canale massimo 27. Nessuna finestra è stata mostrata o letta dal desktop. Le richieste di layout a 96 e 144 DPI non sono una transizione reale fra monitor: il DPI della finestra nativa risulta 96. Il compositore DWM e gesti reali del mouse non sono certificati da una bitmap client. Revisione visuale separata: nessun contorno chiaro interno o sovrapposizione rilevante.

![Reader nativo senza contorno](../../design/precision32/reader.png)
![Controlli nativi](../../design/precision32/controls.png)

## Ricomposizione della trascrizione

La nuova regola elimina ripetizioni fra segmenti audio effettivamente sovrapposti quando cambia soltanto la punteggiatura finale di una parola. Servono almeno due parole di ancoraggio, con caso esatto per questa estensione. Il testo originale non viene riscritto. Identificatori/operatori C++, numeri, valori tra apici, risposte di una parola e frasi senza sovrapposizione restano conservativi. La regola preesistente per token letteralmente equivalenti resta invariata.

Un revisore indipendente ha scelto due casi nuovi: `Set value 'A'.` seguito da `value 'a', not 'A'.`, e `Use ID.` seguito da `Use id, not ID.`. Il primo candidato perdeva il valore minuscolo: il codice Rust reale estratto ha fallito entrambe le prove. Dopo il ritorno dei casi all'implementatore, la stessa verifica passa 2/2; i casi sono permanenti nella suite. Controllate anche barriera ASR, domanda sigillata, nuova trascrizione e retry.

È un miglioramento della ricostruzione dei confini, non una dimostrazione di maggiore accuratezza del modello. Una prova separata su sei clip EN/IT pubbliche o sintetiche e silenzio, due varianti ciascuna, confronta i parametri attuali con `--temperature-inc 0`: 14 esecuzioni, tutti i testi appaiati identici, tempi variabili. La variante non è promossa. Modello Turbo, sorgente, lingua selezionata e parametri predefiniti restano invariati; nessun nuovo download.

## Risposte successive con preparazione riutilizzata

La prima pressione manuale di Rispondi, dopo la barriera ASR completa, prepara la sessione protetta come prima. Dopo il risultato, buffer della domanda e contesto vengono eliminati dal worker. Il solo seed statico può restare pronto per 60 secondi, nella stessa acquisizione e modalità; un nuovo Rispondi invia testo e contesto nuovi. Nessuna richiesta, polling del servizio o risposta automatica durante l'attesa; il worker attende una condvar. L'abbonamento viene ricontrollato prima della nuova domanda.

Stop, errori, cambio acquisizione/modalità, worker terminato e scadenza eliminano la preparazione. Ogni domanda ha una nuova deadline di 85 secondi. Il limite Retry-After sopravvive a Stop. Rimangono modello Sol/Fast pubblicizzato, ragionamento leggero, validazione delle policy, payload testuale protetto e divieto di esecuzione dei dati della call.

Confronto singolo sulla stessa domanda C++, stesso contesto e task inglese, GPT-6.2 Sol/Fast:

| Misura | 0.1.31, preparazione nuova | 0.1.32, seed già pronto |
| --- | ---: | ---: |
| Preparazione |3,160 s |0,020 s |
| Campionamento risposta |5,581 s |5,612 s |
| Prima risposta dal submit |8,780 s |5,641 s |

Il risparmio osservato è 3,139 s, circa 36%, dalla preparazione; l'inferenza non risulta più rapida. Non è una distribuzione statistica, una garanzia per tutte le richieste, o una misura end-to-end di una call. La prima domanda del probe ha richiesto 7,067 s; il vantaggio riguarda il riuso successivo entro il limite.

Il probe usa due domande fisse, 2 richieste utili e 1 seed, entro il massimo 3 invii utili inclusi retry. Pulizia dei buffer verificata dopo ciascun risultato e Stop; l'acknowledgement remoto della cancellazione risulta falso e non viene presentato come successo di cancellazione. Revisore tecnico separato: informazioni essenziali corrette su ownership, stato moved-from, iteratori e weak_ptr; reference counting non esplicitato nella prima risposta e `xvalue` sarebbe più preciso di `rvalue`. Nessuna certificazione generale del modello.

## Validazione e consegna

305 test Rust passati in sequenza, 8 test Python, release locked/offline su input congelati,15 render nascosti. I nuovi casi indipendenti coprono TTL esatto 60 s, tempo retrogrado, Stop con identica generazione successiva, completamento dopo cambio acquisizione, worker terminato e errore alla seconda revisione con attesa del servizio e risposta precedente nascosta. Il controllo di worker terminato è fallito prima del guard e passa dopo la correzione. Una precedente esecuzione parallela ha incontrato tre timeout (waiter, Coach e trasferimento loopback); limiti non allargati. La ripetizione con gli stessi limiti ha poi passato tutti i 305 test anche in parallelo, in 4,30 s. La causa dei timeout transitori non è stata stabilita.

Nessuna nuova dipendenza o timer permanente. La preparazione conservata è al massimo una e ha vita limitata. Non è stata misurata la RAM della UI in una call reale. Binario 2.724.864 byte; SHA-256 `bc8103e874dfa2fe23cda51a1b30780372587f6b38fc171d1eb9257de9cfddad`.

Copia installata aggiornata ad app chiusa con backup 0.1.31, senza avviarla. Impostazioni, posizione/dimensione pannello e manifest Whisper confrontati per hash e invariati. Nessun desktop, microfono o audio di chiamata acquisito. Teams/Discord, monitor reali e compositore restano da verificare nell'uso effettivo.
