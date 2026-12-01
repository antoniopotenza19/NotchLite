# Call capsule, continuità audio e ingresso debole — 0.1.24

Branch `agent/call-panel-redesign`, base `agent/panel-interaction-polish`.
Il ramo `agent/output-capture-diagnosis` conserva il fix audio separato,
integrato prima della nuova UI. L'utente ha identificato il pannello call
come il riquadro da cambiare, approvato il concept e richiesto di eliminare
Riassumi, Esporta e le traduzioni. La segnalazione del flusso interrotto e
della trascrizione IT/EN ha guidato le prove audio successive.

## Forma e comandi

La lettura parte da **560×360 DIP**, con testata 56 e raggio 28. Il contorno
è una regione della finestra vera, non soltanto card disegnate al suo interno.
Il medesimo HWND conserva la policy di cattura. La regione è aggiornata su
dimensione/DPI con trasferimento della risorsa a Windows soltanto dopo successo.

Una superficie grafite contiene due editor nativi sullo stesso fondo e un
divisore sottile. Header con lingua effettiva e stato; lettura con soli
**Rispondi** e **Stop**. Controlli, dimensioni e chiusura rimangono nella
testata. Le azioni rimosse non sono presenti nemmeno come comandi nativi
raggiungibili tramite i vecchi ID. Il backend storico resta separato.

Controlli usa temporaneamente almeno 420×560 DIP, senza riscrivere preferenza
o posizione della lettura. Su un'area utile insufficiente occorre spostare
il pannello su uno schermo più grande. La dimensione minima lettura è 300×320;
su larghezze ridotte il titolo e la scorciatoia visuale cedono spazio ai comandi.
Il preset factory precedente viene migrato, mentre le dimensioni personalizzate
rimangono. Su questo PC il formato 560×360 è stato applicato esplicitamente
dopo l'approvazione dell'utente, con backup del precedente file dimensioni.

Feedback per attesa AI, AI spenta e audio interrotto evita di lasciare una
vecchia risposta senza spiegare il pulsante disabilitato. La scorciatoia è
disegnata solo quando registrata. Per usare Rispondi serve **Trascrivi + AI**:
il semplice **Trascrivi** non abilita richieste AI. Nessun invio automatico.

[Concept approvato](../../design/call-capsule23/approved-concept.png),
[direzione](../../design/call-capsule23/DIRECTION.md) e
[review nativa indipendente](../../design/call-capsule23/NATIVE-REVIEW.md).
Il PNG è disegnato con dati di esempio: non è uno screenshot dell'app nuova.
La vista pillola 56 DIP del concept non è stata implementata; il comando
dimensione usa le viste lettura normale/ingrandita.

## Arresto audio: riproduzione e correzione

Il coordinatore ha riprodotto su Realtek l'errore esatto della 0.1.21:
la diagnostica richiesta per 12 s si è fermata dopo 5079 ms con discontinuità.
Il lavoro di enumerazione COM/dispositivi/processi veniva eseguito sullo
stesso thread prima della lettura audio. Ora la cattura è servita prima,
il catalogo viene rinviato durante avvio/ascolto/arresto, le notifiche sono
conservate e il refresh segue Stop. I controlli della sorgente selezionata,
della sua vita e della revoca rimangono attivi.

Per il solo endpoint render si richiede una riserva di 200 ms al buffer,
senza aggiungere un'attesa fissa; il polling rimane 20 ms. Il percorso per
processo resta invariato. Una reale discontinuità dopo il primo pacchetto
continua ad arrestare il flusso, evitando domande incomplete, con messaggio
italiano. Non viene scelto un altro dispositivo o il microfono come ripiego.
Durante l'ascolto il meter del catalogo non è campionato: la diagnostica lo
dichiara, mentre contatori e picco PCM continuano ad aggiornarsi.

La 0.1.22 ha completato 12 s (1199 pacchetti); la 0.1.23 ha completato un'altra
prova di 12 s (1197). Il livello era quasi nullo, perciò queste prove non
certificano la voce. Un controllo simultaneo di 8 s ha poi misurato **39/32768
sia dal meter Windows sia dai PCM**, senza interruzione. Non ha mostrato
attenuazione nella conversione di quel campione. Una sonda separata in formato
nativo 48 kHz/stereo/float ha confermato livelli coerenti col suo meter.
Le prove sono sequenziali e brevi, non un A/B controllato o una misura di call.

[Contatori sanitizzati](OUTPUT-LEVELS.json),
[review del percorso audio](../audio23/REVIEW.md).
Gli endpoint ID e gli altri metadati locali restano fuori da Git.

## Trascrizione debole e lingua

Un picco 39 non può superare la precedente soglia RMS 180. Prima della
segmentazione, soltanto il PCM posseduto dalla trascrizione riceve ora un
guadagno intero limitato a 32, con target di picco 6000/32768. Silenzio e
ingressi forti restano invariati; nessuna attenuazione, nuova allocazione,
modifica al volume Windows o al playback. La diagnostica upstream resta grezza.
Il gate RMS e il VAD downstream rimangono attivi: non è un denoiser e anche
il rumore eventualmente presente può essere amplificato.

Su una sola fixture pubblica FLEURS, il decoder ha restituito la frase esatta
dall'originale; dalla variante attenuata a picco 40 ha invece scritto «Grazie.».
Dalla stessa variante preparata a picco 1280 ha restituito nuovamente la frase
esatta. L'input preparato a 100 ms coincide byte per byte con quello a 1 s del
test. Il CLI diagnostico bypassa Segmenter: la prova ASR e le regressioni del
gate/controller sono evidenze distinte, non una call integrata o un WER generale.

[Fixture e limiti](QUIET-FIXTURE.json),
[review indipendente dell'ingresso](../audio23/QUIET-REVIEW.md).
Per l'audio misto è stato impostato **Auto** nel profilo, con backup; tutti
gli altri parametri, runtime e modello Turbo Vulkan sono stati conservati.
Serve una nuova sessione di ascolto. Il test di Auto su un campione pubblico
italiano è riuscito, ma non dimostra l'accuratezza delle frasi miste IT/EN.
[Record della sola modifica lingua](LANGUAGE-AUTO.json).

## Validazione e installazione

**256 test e release GNU locked/offline passati** su fonti congelate, dopo
i gate intermedi 247 e 251. Le cinque nuove regressioni del PCM coprono voce
debole, silenzio/rumore digitale 1 bit, impulso isolato, limiti signed/gain e
confini manuali della domanda. I test UI coprono geometria/DPI, separazione
Controlli, lingua effettiva, feedback e ID delle funzioni rimosse.

Il concept è stato generato e ispezionato headless. Graphify AST locale:
54 sorgenti, 2519 nodi, 6603 archi, nessuna rete o token LLM aggiuntivi. Le tre
revisioni hanno perimetri distinti; non sono un audit dell'intera applicazione.
Gli avvisi preesistenti e quelli dei backend ora non esposti restano visibili.

La copia chiusa è stata aggiornata da 0.1.21 a 0.1.23 per applicare il nuovo
formato e poi a **0.1.24** per il PCM debole, con backup e hash verificati.
Il secondo aggiornamento conserva tutte le impostazioni e il layout approvato.
Nessun processo utente interrotto e nessun avvio normale della GUI.

[Impronte e build finale](VALIDATION.json),
[installazione UI](INSTALLED-CAPSULE.json), [installazione finale](INSTALLED.json),
[privacy metadata](PRIVACY-METADATA.json).

Nessun desktop, screenshot, microfono, audio salvato o richiesta AI effettuati.
I soli PCM reali sono stati letti per i livelli e poi scartati. Non sono stati
verificati resa nativa, scrollbar/interlinea, input/focus, cambi DPI reali,
condivisione, RAM/CPU complete o accuratezza su una call effettiva. La richiesta
Windows di esclusione dalle catture resta soggetta ai [limiti del client](../../SCREEN-PRIVACY.md).

## Fonti tecniche

- [WASAPI discontinuità](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/ne-audioclient-_audclnt_bufferflags).
- [Buffer condiviso Initialize](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nf-audioclient-iaudioclient-initialize).
- [Whisper CLI: lingua Auto](https://github.com/ggml-org/whisper.cpp/blob/master/examples/cli/README.md).
- [Google FLEURS, CC BY4.0](https://huggingface.co/datasets/google/fleurs).
