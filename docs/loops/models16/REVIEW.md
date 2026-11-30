# Revisione indipendente delle evidenze ASR — ciclo 16

Data: 30 novembre 2026. Revisore distinto dagli autori dei benchmark Whisper,
glossario e runtime nativo. Questa revisione riguarda il confronto dei profili
modello/motore e i suoi risultati. Non certifica l'app completa o una call reale.

## Esito

Nessun rilievo concreto bloccante trovato nei risultati e nei limiti dichiarati.
La scelta di mantenere Turbo nel percorso attuale è sostenuta da questo piccolo
campione e dal compromesso qualità tecnica/tempo/risorse. Non è dimostrato che
sia il migliore modello ASR possibile su qualsiasi conversazione.

Il revisore ha letto BENCHMARK.md, CPP-HINT.md, NATIVE.md e i relativi scorer,
manifest congelati, driver e ricevute locali. Ha eseguito soltanto ricalcoli su
JSON/testo e confronti di hash. Nessuna inferenza, compilazione, acquisizione,
riproduzione audio, microfono, desktop o nuova richiesta AI è stata avviata.

## Verifiche eseguite

- Lo scorer Whisper ha ricalcolato le **62 coppie primarie**: riferimenti,
  modifiche di parola, termini, completezza delle coppie e ricevute registrate.
  Gli aggregati coincidono con BENCHMARK.md. Sono stati controllati a parte i
  metadati delle **74 invocazioni primarie**, la lingua EN/IT e l'identità dei
  segmenti tra Turbo e Large-v3, non soltanto i totali WER.
- Il confronto nativo ha ricalcolato **24 coppie** e **26 processi primari**.
  Le stesse dodici fixture EN usano gli stessi **13 segmenti PCM** del confronto
  Whisper: file/hash, sovrapposizione e istante di emissione coincidono. I file
  dei segmenti corrispondono agli hash congelati. Le ricevute native indicano
  `backend=Vulkan0`, senza `backend=CPU`, con esito zero; il doctor identifica
  Vulkan0 con RX 9070 XT e CUDA non compilato. È una verifica delle ricevute
  del backend, non della quota di operatori o della VRAM complessiva.
- La ricomposizione del tempo seriale e del primo testo modellato è coerente
  con gli istanti di emissione e le durate di ciascun processo. Le trascrizioni
  dei singoli segmenti nativi corrispondono allo stdout registrato. Sono stati
  ricontrollati cinque hash dei manifest, risultati e driver pubblicati.
- La normalizzazione delle sei clip EN naturali è dichiarata e uguale per i
  bracci appaiati. Le ricevute di conversione indipendente confermano sorgenti
  float32 con livelli molto bassi, non una seconda divisione per 32768.
  Il benchmark non presenta tali input normalizzati come qualità del percorso
  su audio EN originale sotto soglia. IT resta un gruppo di regressione distinto.
- Gli alias tecnici erano fissati nei manifest, e vengono condivisi tra i
  profili. Le mancate corrispondenze lette nei risultati sono errori effettivi
  rispetto agli alias, non esclusioni di semplici grafie con trattino:
  ad esempio `evalue`, `nl value` e `constexpair` non equivalgono ai termini
  attesi. WER e fedeltà dei termini sono correttamente tenuti separati.

I ricalcoli confermano sul gruppo C++ EN: Turbo e Large-v3 **18/19** termini;
Nemotron EN e Parakeet v3 **16/19**. Le mediane processo sono circa **1,215 s**,
**2,242 s**, **1,540 s** e **0,725 s** rispettivamente. Parakeet è più rapido nel
profilo provato, ma non conserva tutti i termini mantenuti da Whisper. Il
riepilogo della memoria distingue correttamente working set e private commit
campionato; non li somma né li presenta come RAM fisica/VRAM dell'intero sistema.

## Glossario e streaming

La prima prova `--prompt` con `--max-context 0` è correttamente riconosciuta
come trattamento non applicato. Non viene usata per concludere che un prompt
attivo sia inefficace. Nel confronto successivo entrambi i bracci usano contesto
224; il driver cambia soltanto l'aggiunta del glossario, conservando pesi,
lingua, VAD, segmentazione e parametri di decodifica.

Il medesimo scorer ha ricalcolato le **28 righe primarie** della prova 224.
Conferma 13→9 modifiche su 90 parole C++ ma sempre 18/19 termini; i naturali
peggiorano da 4→11 modifiche su 87 parole. La frase generica aggiunta nel
negativo naturale è presente nel raw. Il rapporto distingue tale allucinazione
dal contatore dei soli termini di glossario assenti. L'assenza di recupero dei
termini e la regressione naturale sostengono lo scarto del candidato, senza
pretendere validazione cieca delle due frasi di sviluppo già riutilizzate.

La prova Nemotron `--stream` su file registra un solo blocco stdout finale a
circa 1,478 s, con fine processo circa 1,515 s. Il passo interno riportato di
160 ms non è chiamato latenza audio→testo stabile. Sono correttamente separati
file alimentato più velocemente del tempo reale, risultati intermedi non
osservabili e un eventuale adapter incrementale ancora da validare.

## Limiti mantenuti

Il confronto tra famiglie è di profili pratici: Whisper Q5 con Silero e decoder
beam/best-of 5, nativi Q8 con decoder greedy e senza VAD aggiuntivo. Non isola
causalmente i pesi, la quantizzazione o il runtime. Avvio/caricamento sono inclusi
nelle durate; cache, ordine e numero limitato di ripetizioni non consentono
intervalli statistici o una graduatoria universale.

Il campione tecnico è sintetico e quello naturale è read speech piccolo,
normalizzato per EN. Non prova accenti, rumore, sovrapposizioni, turni dialogici,
codec o prestazioni della prossima call dell'utente. I profili nativi eseguiti
non sono integrati nell'app e non equivalgono a una misura di ogni alternativa
più recente descritta nella ricerca. Nessun nuovo motore viene promosso per
un valore teorico di streaming o per la sola WER aggregata.

Verdetto: evidenze coerenti per la scelta limitata e documentata di Turbo.
Nessuna richiesta di correzione aperta in questa revisione delle evidenze.
La correttezza dell'interfaccia, l'avvio effettivo su Teams/Discord e la latenza
completa parlato→suggerimento restano verifiche distinte del coordinatore.
