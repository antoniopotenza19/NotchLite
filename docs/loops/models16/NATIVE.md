# Confronto nativo ASR — inglese C++ e Windows/Vulkan

Data: **30 novembre 2026**. Questo esperimento aggiunge due profili nativi
al confronto Whisper del loop, senza cambiare il motore o le impostazioni
installate di NotchLite. Il risultato sostiene **Turbo come compromesso per
la preparazione attuale**, non una graduatoria universale dei modelli.

## Risultato sul campione fisso

Sono gli stessi 12 input inglesi del confronto Whisper: sei clip FLEURS
naturali normalizzati e sei domande C++ sintetiche della voce SAPI Zira.
Totale: 177 parole di riferimento e 19 concetti tecnici attesi. Ogni modello
riceve gli **stessi 13 segmenti PCM** emessi dal Segmenter Rust di produzione
(cap 6 s, pausa 600 ms), con hash, sovrapposizioni e tempi di emissione fissati
prima delle inferenze native. Le ipotesi vengono unite dallo stesso harness
Rust `merge`; non si confronta un intero clip nativo con un segmento Whisper.

| Profilo | Errori naturali / 87 parole | Errori C++ / 90 parole | Concetti C++ conservati | Mediana processo C++, s | Massimo working set, MiB | Massimo private campionato, MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Whisper Turbo Q5_0, runtime 195 |4|13|18/19|1,215|129,99|1725,49|
| Whisper Large-v3 Q5_0, runtime 195 |3|12|18/19|2,242|131,10|2982,98|
| Nemotron EN Q8_0, NeMo-Speech.cpp 0.3.0 |9|10|16/19|1,540|116,29|5253,14|
| Parakeet TDT v3 Q8_0, NeMo-Speech.cpp 0.3.0 |3|13|16/19|0,725|131,79|6468,75|

Le colonne di memoria riportano massimi fra tutti i processi primari del
profilo; la mediana temporale riguarda soltanto i sei processi C++.
Il gruppo naturale contiene sette processi per profilo, perché un clip
produce due segmenti. I processi terminano fra i segmenti: questi tempi
includono avvio, caricamento e inferenza, non rappresentano un servizio
residente o la sola durata del kernel.

**WER e fedeltà tecnica non coincidono.** La normalizzazione considera
parole e punteggiatura, mentre nomi come RAII e identificatori C++ possono
essere resi in forme diverse. Per questo si mantengono i due indicatori e
gli alias fissati prima dell'esperimento. Con tali alias, Turbo perde
`constexpr`, Large-v3 perde RAII, Nemotron perde `rvalue`, RAII e `constexpr`,
Parakeet perde `lvalue`, `rvalue` e `constexpr`. I due modelli Whisper
conservano 18/19 concetti, con errori differenti: non c'è un vincitore assoluto
neppure tra loro. Il vantaggio di velocità di Parakeet non basta a promuoverlo
per queste domande C++.

I due controlli nativi su silenzio hanno prodotto testo vuoto. Non sono
inclusi nei 24 risultati primari o nelle mediane. Nessun modello o profilo
predefinito è stato sostituito in seguito al confronto.

## Percorso eseguito e confini

Runtime ufficiale [NeMo-Speech.cpp v0.3.0](https://github.com/NVIDIA/NeMo-Speech.cpp/releases/tag/v0.3.0),
tag risolto al commit `20999cc921d2b14aa58708f61756a8b2e787ba20`.
Archivio Windows x64 Vulkan verificato prima dell'estrazione, con nomi
consentiti, controllo di traversamento/link, dimensione totale limitata ed
estrazione dei soli binari/dati/header/avvisi necessari. La versione, l'help
generale e l'help `transcribe` sono stati eseguiti con deadline di 15 s.
Non sono stati eseguiti installer o modifiche di PATH, driver o profili.

La diagnosi del runtime ha associato **Vulkan0 alla AMD Radeon RX 9070 XT**
e Vulkan1 alla GPU integrata. Il pacchetto riporta Vulkan compilato e CUDA
assente. Ogni processo usa esplicitamente `--device vulkan:0`; il suo
riscontro di modello contiene `backend=Vulkan0`. Sono verifiche della
selezione effettiva dichiarata dal runtime, non una misura di VRAM o della
percentuale di operatori GPU. Non è stato usato un ripiego CPU silenzioso.

Le chiamate native usano un WAV e un GGUF locale esistente, output testo,
log verbose, `--no-warmup` e `--no-batching`; nessun VAD o word boosting
aggiuntivo. I profili Whisper usano Q5, beam/best-of 5, Silero e quattro
thread come descritto nel rapporto principale. I profili nativi usano Q8
e il decoder greedy predefinito. È quindi un confronto pratico di **profili
motore/modello**, non l'isolamento causale dei soli pesi o della quantizzazione.
Le variabili di backend ereditate sono filtrate nel solo processo figlio.
Il percorso locale esplicito evita il pull automatico del modello predefinito.

Gli avvii dei due modelli si alternano per clip; ogni processo ha deadline
45 s e l'intero batch limite 6 minuti. Tutti i 26 processi primari e i due
controlli su silenzio sono terminati con successo. La prima prova nativa
extra, esclusa dalle mediane, ha impiegato 3,656 s: working set 171,63 MiB,
private campionato 5334,59 MiB. Non si descrive questa prova come cold boot;
pesi e librerie possono già essere nella cache del sistema.

**Working set, private e memoria GPU sono grandezze diverse.** Qui private
è il valore campionato dal contatore del processo Windows, non RAM fisica
residente. Non viene sommato al working set o alla VRAM. Il campionamento
avviene ogni 20 ms e può perdere picchi. Le misure escludono GUI NotchLite,
Codex e gli altri processi; il runtime nativo non è stato integrato nell'app.

## Controllo separato del percorso file streaming

Dopo il batch è stata eseguita una sola prova Nemotron EN sul primo segmento
naturale, usando `--stream`. Il runtime ha riportato passi di 160 ms, ma lo
stdout ha mostrato **un solo blocco finale**, arrivato a 1,478 s; il processo
è terminato in 1,515 s. Non erano osservabili ipotesi intermedie nel percorso
CLI provato. Il file è alimentato più velocemente del parlato reale.

Questa prova non misura primo testo stabile di una call e non dimostra
una risposta in 160 ms. Un adapter incrementale o la C ABI richiederebbero
un esperimento diverso, con alimentazione temporizzata, risultati parziali,
endpoint e rilascio su Stop. La [guida CLI della versione fissata](https://github.com/NVIDIA/NeMo-Speech.cpp/blob/20999cc921d2b14aa58708f61756a8b2e787ba20/docs/cli.md#transcribe-audio)
distingue tale percorso file da `--live`; quest'ultimo non è stato eseguito.

## Audit e provenienza

`score_native.py RESULTS.jsonl MANIFEST.json --shared-scorer SCORE_MODELS.py`
ricalcola gli errori e i concetti usando le funzioni del confronto Whisper
con hash corrispondente alla snapshot. Verifica 24 coppie modello/fixture,
input/segmenti esatti, esiti e ricevute dichiarate, ricomposizione del tempo
modellato e aggregati. Non avvia modelli, audio o rete. Sono passati anche
controlli che rifiutano conteggio alterato, coppia duplicata e hash di segmento
cambiato. File grezzi, riferimenti e log rimangono nella cartella di lavoro
privata; il report pubblico non include percorsi utente o trascrizioni reali.

| Evidenza | SHA-256 |
| --- | --- |
| Archivio runtime Vulkan |`72b3b8b41bfe2be0320eff4e9d310594e4f99deefcde4a157799a039656963ce`|
| CLI estratto |`bc0f3938f48bae0d744400e342fd90167cd2f770fef87c117e24a32201e1f775`|
| Nemotron EN Q8_0 |`d9a01898d2a611c8764e23a1c2f45e70bbd5a425dc4de93692ac951dd603812d`|
| Parakeet v3 Q8_0 |`e3880d0aaaaf2c308ea2c35016b2b895c423eb3fda924c1b463d1c19b7f4d32e`|
| Manifest nativo congelato |`be6617601344627119d9f6760d2f7fc8ffdae7c24f3f10236b9dfd173ac173f9`|
| Risultati primari nativi JSONL |`315ad2107cc81d769600395dd30c5e931e547575b25026c88d6e903aacabc92a`|
| Driver del batch primario |`db04fc1636896f9e8bee46e44030d9a6c8043d5b707e54bb3ce21360c33728fa`|
| Scorer comune congelato |`168d2fcadb1f3c4638ab5e13894e6f06adb777b0f6ec8d5810b6a188cf811791`|
| Prova file streaming |`f8d742c5fe61a8f554f5384c3d3b89847f7a2b14efc30287c569d32d3aa436bf`|

I GGUF ufficiali e le revisioni sono elencati in `ALTERNATIVES.md` sul ramo
di ricerca. Pesi Nemotron EN: NVIDIA Open Model License; pesi Parakeet v3:
CC BY 4.0; runtime e avvisi NVIDIA/terze parti conservati nell'estrazione.
Nessun peso o nuovo runtime è distribuito nel pacchetto di NotchLite da
questo esperimento. FLEURS è attribuito a Google, CC BY 4.0; i dettagli di
selezione e guadagno del segnale sono nel rapporto del confronto Whisper.

Il campione è piccolo: sei voci naturali e una voce sintetica tecnica,
senza accenti, interruzioni, codec, rumore o dialogo rappresentativi della
call dell'utente. Nessun desktop, microfono, chiamata, riproduzione audio,
server HTTP/WebSocket o suggerimento AI è stato usato da questo esperimento.
Il profilo Turbo resta una scelta supportata dai dati disponibili per la
preparazione attuale, non il migliore possibile in ogni conversazione.
