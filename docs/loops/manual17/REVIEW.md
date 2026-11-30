# Revisione indipendente — risposta AI soltanto su richiesta

Stato: revisione statica chiusa sul freeze `f7c3e17`, versione0.1.16.
Il P2 segnalato è corretto in `e9b14a1`, nessun altro rilievo concreto
aperto. Metodo: AGENTS e Ponytail Review
del repository. Il revisore modifica soltanto questo rapporto: nessun
indice Git, produzione, test, cargo, API, audio, desktop o runtime avviato.

## Cosa cambia

La modalità Trascrivi+AI abilita una successiva richiesta esplicita dal
pulsante Rispondi o Ctrl+Alt+Spazio. CallSession non crea più Coach: la
trascrizione della sorgente confermata continua, mentre solo il comando
sigilla la domanda e prepara un task finito di rilettura/risposta. Nessun
microfono è aggiunto da questo flusso.

## Rilievo corretto

1. **Una domanda breve può non ricevere il comando prima del tick (P2).**
   `review_action` richiede `view.can_review`; inizialmente questo dipende
   solo dal materiale già arrivato a CallSession. L'audio può essere nella
   coda AudioMonitor, in attesa del tick UI: in tale intervallo il pulsante
   resta disabilitato e WM_HOTKEY scarta la richiesta. Il controller non
   raggiunge `take_boundary_audio`, che dovrebbe proprio scaricare questa
   coda al tasto. Caso: prima domanda breve o nuova domanda subito dopo ack,
   tasto premuto prima del refresh successivo. Non è una perdita della
   trascrizione, ma il comando esplicito viene ignorato.

   Correzione proposta: quando la sessione manuale autorizzata è attiva,
   non busy e senza gap, permettere il comando anche se CallSession sembra
   vuota. Il controller deve prima drenare AudioMonitor e poi rifiutare
   l'effettiva domanda vuota. La correzione `e9b14a1` usa `allows_request`
   come permesso di gestire il tasto, senza prevedere se il testo è pronto.
   `begin_review` resta l'autorità che rifiuta il vuoto prima di inviare AI.
   Il revisore ha riletto codice e regressione pura: idle prima del tick,
   empty press senza invio, post-ack riabilitato, busy e overflow bloccati.
   Rilievo chiuso.

## Confini letti

- La FIFO applicativa ammette quattro segmenti differiti e uno in volo;
  non invia il successivo fino al polling del precedente. Ordine inatteso,
  esito perso o coda piena producono errore esplicito, senza sostituire
  silenziosamente una parte della domanda.
- Il comando drena atomicamente la coda PCM e il frame parziale, poi sigilla
  soltanto voce nuova nel Segmenter. L'overlap trattenuto non genera da solo
  un nuovo segmento. Il boundary è l'ultimo ID assegnato; l'invio attende
  gli esiti fino a quell'ID e seleziona solo unità testuali con ID minore o
  uguale. Le unità successive restano per la domanda seguente.
- Il confine riguarda i campioni **già consegnati alla coda**. Non prova che
  ogni campione presente nel dispositivo o in un buffer OS al momento fisico
  del tasto sia stato acquisito; nessun timestamp hardware è verificato.
- Il buffer contiene massimo16 KiB/256 unità. Un overflow registra un gap
  e impedisce richieste incomplete. Una richiesta fallita mantiene boundary,
  testo già sigillato, contesto e lingua; un nuovo tasto riattiva la stessa
  domanda. Il tick non ritenta da solo una richiesta Failed. I retry di
  trasporto/quota restano quelli limitati del singolo task, non un ciclo
  automatico di nuove domande.
- L'ack richiede il boundary in volo e precede la pubblicazione del testo;
  solo allora vengono rimosse le unità vecchie. Generation ed epoch sono
  ricontrollati nel controller. Stop revoca prima l'audio e poi task/ASR;
  il cambio owner viene gestito da tick_call prima di take_review e degli
  esiti AI. Nessun risultato tardivo deve diventare la risposta corrente.
- ReviewReply IT/EN/Auto è finito e accetta l'intera domanda fino16 KiB,
  senza la tail dei Reply continui. Riusa prompt entro4.000 byte, map/reduce
  e limiti di tentativi/deadline già corretti. Le istruzioni preservano
  negazioni, numeri, identificatori e incertezze; vietano completamenti
  inventati e chiedono chiarimento per domanda ambigua. Questo è un vincolo
  del prompt, non una certificazione della ricostruzione ASR.

## Scorciatoia e UI

La registrazione nativa è legata alla finestra call visibile e alla modalità
AI consentita; non usa hook. ID, tasto e modificatori vengono controllati
prima di accodare il comando, senza consumarlo nel dialog routing. Il
pulsante nascosto nella vista Controlli non è azionabile tramite il suo
WM_COMMAND; WM_HOTKEY segue una policy separata e può operare con un'altra
app in primo piano. Busy e duplicati impediscono domande concorrenti.
Stop ha priorità e rimuove richieste in coda.

Una collisione di registrazione lascia il pulsante disponibile e rende
visibile il fallback; hide, minimizzazione, chiusura, distruzione e Drop
ritirano la registrazione. Sono stati letti anche i contratti Microsoft di
[RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey)
e [WM_HOTKEY](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-hotkey).
I test puri di geometria e policy non provano la tastiera nativa o il layout
effettivamente renderizzato.

## Limiti della verifica

La prova integrata file-only annunciata dall'integratore userà WAV pubblici
o sintetici e il percorso ASR/model reale con tasto simulato. Non è stata
eseguita dal revisore e non equivale a cattura della call, microfono, hotkey
globale Windows o condivisione schermo. Build, test e misure devono essere
legati al freeze finale; nessun esito viene anticipato in questo checkpoint.

Il relativo esempio è stato letto: importa moduli Session/STT/AI reali,
usa soltanto una struct AudioChunk, valida WAV locali limitati e richiede
`--with-ai` prima di invocare il provider. Controlla due boundary distinti,
ack e conservazione del testo successivo. Non esercita il drain del vero
AudioMonitor, la scorciatoia Windows o la precisione del momento fisico
del tasto: questi percorsi sono coperti qui dalla lettura e dai test puri,
senza attribuire loro un'esecuzione nativa.

## Snapshot della lettura finale

UI: `9e9e09e` e `2f92334`; pipeline: `5df700c` e correzione `e9b14a1`.
Il freeze `f7c3e17` conserva i byte già letti di assist/call_ai. Il delta
finale rende espliciti i percorsi dei sottomoduli protocol/transport in
codex_bridge, così l'esempio include gli stessi moduli reali della app,
senza cambiarne logica o visibilità. L'esempio elimina soltanto l'import
Arc inutilizzato; Cargo passa a0.1.16 senza nuove dipendenze. Il revisore
ha letto il delta e ricalcolato le impronte. Un successivo cambio dei byte
indicati richiede confronto del delta.

| File | SHA-256 |
| --- | --- |
| `src/assist.rs` | `c4955d50c6f9385073c668f47574542073740b21db128b3d0c34082694836c57` |
| `src/call_ai.rs` | `d9d0e94a269efb44023610ffc4bd85082ad2a6ebb96f53234451bcb6515a24cf` |
| `src/call_session.rs` | `66160f1093c497a092977cfb6f0f01bb95cb7ecc2f81e2eb76d7f2d37bdf564a` |
| `src/call_audio.rs` | `201ab026a7555ca3fe726c03051242c61014653fda7f1e6cffd57726bd0e1fc5` |
| `src/call_stt.rs` | `3790b57bebc83a1e9c71b3d10b5bbc56544d010beebf248f1990f57b547cedab` |
| `src/assist_overlay.rs` | `fece1b1c98608394c195277d75dfab690a55c242f75c9fa4363da94139f0265f` |
| `src/assist_layout.rs` | `c77bdc18b359ed249c44d5ced3c9dbc94f4e4482186899978c60b78f62931096` |
| `examples/manual_review_replay.rs` | `04baf3f125a85d2291c63e51c09e6269b9e0725314e0043295f16388056bc489` |
| `src/codex_bridge.rs` | `5772bb830538fc93bdb407cb8993cdccedfb8c94200e3f903b56cd8c0dd5a3e5` |
| `Cargo.toml` | `26e0169102095666f286b37f3907c0eca3e7ba4373fa4d76ed8d2e1e969830d6` |
| `Cargo.lock` | `5850b1a9f38ba049d29fc5c017d611291ead0b5206d8964330a1679b338101eb` |

L'integratore riporta gate finale con212 test superati e release riuscita.
Il revisore non ha eseguito Cargo o il replay; la relativa evidenza runtime
viene registrata separatamente dall'integratore.

Verdetto finale statico: nessun rilievo concreto aperto nel
perimetro assegnato; idoneo al gate d'integrazione sui byte indicati.
Conservare i limiti della prova file-only rispetto a OS, hotkey e cattura
reale, oltre a quelli della ricostruzione AI.
