# Revisione indipendente — cattura dell’uscita audio scelta

Stato: revisione statica chiusa sul freeze della preview0.1.18, prima del
commit finale. Data della revisione: 1 dicembre2026. Nessun rilievo
concreto aperto nel perimetro letto.

La modifica aggiunge una scelta esplicita di dispositivo di riproduzione
(cuffie o altoparlanti) al catalogo delle sorgenti. Il perimetro comprende
il mix delle app riprodotto su quell’uscita; il microfono resta escluso.
La richiesta dell’utente autorizza questa nuova modalità e prevale sulla
vecchia restrizione ai soli processi. Non autorizza un ripiego automatico
verso un’altra uscita o una cattura avviata senza la scelta e conferma.

## Metodo e perimetro

Letti AGENTS, skill locale Ponytail Review, checklist originale e percorso
connesso catalogo → chiave/identità → consenso → worker MTA → pacchetti PCM,
oltre a selezione UI, Stop/generazione e diagnostiche CLI. Carico atteso:
un utente Windows, un ascolto attivo, catalogo e code limitati.

Il revisore modifica soltanto questo rapporto. Non ha eseguito Cargo,
native capture, audio, riproduzione, ASR, richieste AI, finestre o desktop.
Le prove dell’integratore vanno attribuite separatamente al relativo freeze.
La [documentazione Microsoft sul loopback](https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording)
identifica il percorso tramite un dispositivo render e shared mode; il
controllo del sorgente verifica come vengono rispettati questi confini.

## Rilievi corretti prima del freeze

1. **Recupero delle sorgenti app dopo errore iniziale (P2, chiuso).**
   Il primo delta conservava Device con manager=None dopo un errore
   transitorio, senza riprovare, e nascondeva le app fino al riavvio.
   Ora connect_sessions ritenta nel refresh esistente; reset_sessions
   rilascia registrazioni/sessioni anche dopo errore enumerator, mantenendo
   l’endpoint e il meter disponibili. Correzione letta nel sorgente, non
   riprodotta con un errore COM reale dal revisore.

2. **Perimetro nascosto da nomi lunghi (chiuso).**
   CALL_SCOPE ha40DIP; anteporre un friendlyname fino160caratteri poteva
   spostare la descrizione del mix e del microfono fuori dalle righe
   visibili. Ora per l’output il campo usa il testo breve «Audio di tutte
   le app su questa uscita. Microfono escluso.» Il nome resta nel combo.
   La geometria è stata letta, non renderizzata sul desktop.

3. **Chiave numerica fra due monitor CLI (vincolo recepito).**
   Una chiave appartiene al singolo catalogo; list e check in due processi
   non possono usarla da sola. Il check finale richiede --output-id esatto,
   cerca lo stesso ID nel catalogo corrente e conferma la relativa chiave.
   --output-key è rifiutato, come scelta implicita/default e flag duplicati.
   Il parsing di argomenti e durata avviene prima dell’avvio del monitor.

## Confini riletti nel freeze

- Sono enumerati soltanto endpoint eRender attivi, anche senza app audio.
  L’indisponibilità del manager delle sessioni non elimina l’uscita.
  Nome e marker default sono etichette; l’identità della chiave contiene
  l’ID, non nome, picco o ruolo default. Il budget finale128 dà priorità
  alle uscite, poi ai processi esatti e alle varianti Teams.
- Gli output non entrano in suggested, non generano una proposta di call
  e non confermano automaticamente. La UI presenta perimetro e scelta;
  Trascrivi e Trascrivi+AI restano azioni distinte. La modalità AI conserva
  il comando esplicito Rispondi/Ctrl+Caps Lock e il relativo Stop.
- open_render_device controlla lunghezza UTF-16/NUL, ottiene l’ID richiesto,
  ricontrolla l’ID effettivo, eRender e stato attivo prima di Activate
  IAudioClient. Non apre un client su eCapture, non consulta il default
  come ripiego e non passa dal ramo output a quello processo su errore.
- SourceGuard mantiene l’endpoint per la vita dello stream. Il client è
  inizializzato shared/loopback e richiede PCM16 mono16k con conversione
  Windows. Decode e limiti dei pacchetti rimangono coerenti col formato
  richiesto; non è stata presunta la forma nativa del mix del dispositivo.
- Generazione e stato controllano consegna/avvio; Stop revoca prima della
  pulizia. Lo stream viene arrestato prima del rilascio del source guard.
  Rimozione, invalidazione o errori arrestano, senza selezionare un nuovo
  default o riaprire un’uscita diversa. Il ramo processi resta distinto.
- Metadata list/counts non chiama confirm. Il check separato richiede ID e
  durata2..30s; drena e scarta PCM, conserva solo contatori, poi ferma il
  monitor. Non invoca STT, AI, file audio o GUI. Un check completato o un
  picco sopra silenzio digitale non sono prova di voce/accuratezza ASR.
- Letti test su scelta per ID, default/rename, flow eCapture rifiutato,
  device inattivo o cambiato, UTF-16/NUL, sorgenti non miste, parsing e
  durata, oltre alle regressioni esistenti di Stop/coda/identità.

## Limiti delle prove

L’integratore ha comunicato7uscite trovate con una lettura di soli
metadati. Questa lettura da sola non prova una cattura dal dispositivo.

Dopo il freeze l’utente ha scelto l’uscita scelta e il coordinatore ha
comunicato una prova CLI di12s sull’ID esatto del catalogo locale:
completed/listening=true, error=null,1198pacchetti,191649campioni,
piccoPCM3977/32768 e0pacchetti con flagSilentWindows. Ha dichiarato
assenza di microfono, file audio, trascrizione, AI e GUI. Il report della
prova mostra dunque PCM sopra silenzio digitale sul dispositivo logico
scelto; non dimostra parlato intelligibile o qualità ASR. Il coordinatore
conserva i dati pubblicabili sanificati separatamente in OUTPUT-LEVEL.json,
senza ID endpoint o label personalizzate.

Questi numeri sono attribuiti al coordinatore: il revisore non ha eseguito
la lettura dei metadati, la cattura o alcun altro runtime e non ne ha
ripetuto la misura. Ricontrollate tutte le nove impronte del freeze:
sorgenti invariati, nessuna nuova lettura statica richiesta da questa
sola comunicazione runtime.

Restano distinte la build/test dell’integratore, questa misura del livello
dell’uscita logica selezionata e una vera call con parlato noto. Non verificati
collegamento fisico cuffie/altoparlanti, Teams, cambio default durante
ascolto, disconnessione nativa, GUI/DPI, condivisione schermo, accuratezza
o latenza ASR e RAM durante la cattura. Il codice non identifica il
parlante; voce propria riprodotta o eco remota appartengono al render scelto.

## Impronte della lettura finale

Base del branch: `f3b94bf`. I byte seguenti sono il freeze letto, non una
certificazione del comportamento del driver. Un successivo cambiamento
richiede confronto del delta.

| File | SHA-256 |
| --- | --- |
| `AGENTS.md` | `b04106d1f2abd38c32f2f27d7cbf15102af81dfb543316f85bda29421b8dc4e6` |
| `src/call_audio.rs` | `7afb18acd078e1ad9e30a48d4ba02b308e3ed73e320fefb2582ef8a2d6e52bc3` |
| `src/call_audio/windows.rs` | `2e6fbcf27a845288b8e94d5ef2422f0d73fbe4e83ede8862cdab41de8fec584c` |
| `src/call_audio/capture.rs` | `8c169ef4fd65f3995b20f5fe259700209f4032183a08a3f89b6eafc8e2225405` |
| `src/assist.rs` | `a3c400dc21a5e1be334a214e641c1a510458ad810d987fea00db096a80a182d3` |
| `src/assist_overlay.rs` | `d97c036010304a21d4633eac4eef8422aa15d2a213691d3ee3cdee2c661a018f` |
| `src/call_session.rs` | `2474875d2e8fab994e26a05358b05c69f8bfa961fbea8d0abcd77afc44ffd603` |
| `Cargo.toml` | `2da4d8d202d575b4db8dcd96438016453cc5be3a1b0fd33a762e77508e75fe5e` |
| `Cargo.lock` | `0c61d7d2207ceb7592513b2526db4f4c1ed94800ab78f3181fa3ee9c32cc146b` |

Verdetto statico: nessun rilievo concreto aperto; idoneo al gate di
integrazione e alla prova esplicita dell’uscita scelta. Conservare la
separazione fra codice/test puri, metadati, livelli audio e call reale.
