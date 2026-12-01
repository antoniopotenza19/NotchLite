# Revisione indipendente — pannello grafite mobile

Stato: revisione statica chiusa sui byte riportati sotto; nessun rilievo
concreto aperto. Metodo: AGENTS e Ponytail Review del repository.
Il revisore modifica soltanto questo rapporto: nessun indice Git,
produzione, Cargo, GUI, audio, desktop o cattura avviati.

## Cosa cambia

Il pannello call usa ruoli tipografici Segoe UI Variable Text e superfici
opache grafite, con vetro DWM limitato alla cornice. Il titolo GDI è una
zona nativa di spostamento; posizione e dimensione vengono conservate
separatamente senza ricaricare il consenso audio.

Lo spostamento è entro il work area del monitor Assistant assegnato,
sotto la fascia della notch. Il cambio di monitor resta in Settings.
Doppio clic sul titolo ripristina l’ancoraggio soltanto se quel layout
entra nello spazio disponibile. La finestra rimane un top-level del
processo NotchLite, senza owner Teams o Codex.

| Before | After | Why |
| --- | --- | --- |
| Un solo font UI15 per il testo call | UI13, lettura16, titolo17 e label12 con una famiglia di sistema | Il corpo può mantenere la propria misura senza ingrandire ogni controllo |
| Posizione ancorata a destra | Offset DIP sul deviceID, clamp e reset esplicito | Il refresh non deve cancellare uno spostamento volontario |
| Cornice DWM e testo GDI | Cornice DWM rifinita e testo ancora opaco | Il materiale non riduce il contrasto dei contenuti |

La tabella descrive valori e codice, non una comparazione di schermate.

## Rilievi chiusi

1. **Errore di salvataggio posizione non visibile (P2).** Se il file della
   posizione non era scrivibile, position_failed non cambiava il testo
   del pulsante; la sola caption Win32 non era visibile sotto il titolo
   GDI/tray. Corretto: resize_label mostra Non salvato se uno dei due
   salvataggi fallisce e l’handler del pulsante ritenta entrambi.
2. **Fit manuale diverso nel refresh (P2).** Il resize manuale ammetteva
   tutta la larghezza, mentre il refresh riservava ancora la dashboard.
   Nel work1080px/DPI96 una call da1000px veniva ridotta a712px al refresh.
   Corretto: panel_layout usa lo stesso fit indipendente nel caso floating;
   il test copre dimensioni e posizione con comparsa della dashboard.
3. **Reset automatico non valido persiste la perdita della posizione
   (P2, caso proposto dal coordinatore e confermato in review).** Nel
   work640×1000/DPI96 i due pannelli possono stare in floating, ma non
   nell’ancoraggio affiancato che richiede almeno668px. Il doppio clic
   cancellava la posizione e ignorava Err, salvando un layout non valido.
   Corretto: su Err vengono ripristinati posizione e flag precedente,
   compare un avviso e non viene salvato il reset. La regressione pura
   distingue floating valido da ancorato non valido; la transazione del
   relativo handler è stata letta, non eseguita come gesto Windows.

## Controlli del codice

Letti il ciclo OverlayManager, i chiamanti Assistant e tutti i percorsi di
resize/move/refresh interessati, non solo il diff. Il carico atteso è un
pannello locale con aggiornamenti di trascrizione, una richiesta AI
esplicita e due finestre ausiliarie, non un servizio multiutente.

Il titolo Call non è più una child STATIC che possa intercettare il drag.
La classe condivisa usa CS_DBLCLKS anche se viene creata prima la dashboard.
Il test di hit region distingue titolo, area pulsanti, bordi e contenuto
alle DPI indicate. Editor e pulsanti conservano le proprie finestre figlie.
WM_MOVING esegue soltanto il clamp; la persistenza avviene a fine gesto.
Il confronto con il rettangolo iniziale evita di creare una posizione
manuale quando Escape ripristina l’origine. Il semplice move non invia
azioni Stop o richieste AI. Le vere transizioni DPI/display/settings
conservano hide e revoca come nel baseline.

La preferenza posizione è un JSON limitato/versionato e distinto dalle
impostazioni generali. La conversione usa i64, è relativa al monitor e
richiede fit completo; monitor differente o dati invalidi tornano al layout
automatico. Test coprono coordinate negative, DPI, limiti, file incompleti
e oversize. Il file contiene monitor/offset, senza testo della call.

I quattro HFONT e i brush sono riutilizzati e liberati dal proprietario.
I child ricevono WM_SETFONT prima del rilascio delle vecchie risorse;
fallimenti dopo l’allocazione passano dal Drop. Nessuna nuova animazione,
thread, timer o acquisizione viene introdotta dal materiale o dalla
posizione. Non è una misura della RAM del processo.

## Protezione dalle catture

La policy viene applicata sul top-level posseduto prima della prima
visualizzazione e nelle transizioni che possono ricrearlo/rimostrarlo.
Il drag non ricrea l’HWND né aggiunge un owner esterno. Gli errori della
policy richiesta mantengono il comportamento di chiusura/occultamento
esistente. La lettura non ha trovato una nuova finestra non protetta o
una rimozione dell’affinità nel percorso grafico/move.

Il coordinatore ha riferito appearance=graphite ed exclude_from_capture=1
sul profilo in uso; questo dato di configurazione non è una prova video.
[SetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity)
è una richiesta Windows ai percorsi di acquisizione che la rispettano.
Non viene promessa esclusione universale né collaudata la condivisione
di una singola finestra Teams. Il report non modifica le finestre di altre
applicazioni né verifica il comportamento dei loro client di cattura.

## Prove e limiti

Il coordinatore ha comunicato233 test passati sul freeze finale; la release
finale era in corso al momento della lettura. Build, log e diagnostiche
sono registrati separatamente dall’integratore, che li ha eseguiti.
Il revisore non ha avviato Cargo o il comando privacy.

Trascinamento Windows reale, clic e doppio clic, DPI, monitor scollegato,
resa del font/vetro, navigazione con tastiera, condivisione Teams e RAM
restano non verificati da questa review. Un test geometrico, il contrasto
calcolato o un’API accettata non sostituiscono tali prove. Il rispetto
visivo del brief non è stato giudicato da una schermata.

## Snapshot letto

Queste impronte identificano i byte del freeze letto. Un cambiamento
successivo richiede confronto del delta.

| File | SHA-256 |
| --- | --- |
| `src/assist_overlay.rs` | `bec05b5096a900a27ebf5ceb252f2f704b970e54de0db0f0173607d09a753fe0` |
| `src/assist_glass.rs` | `060c4630f31d2768b0d812ce02ae1eaac84c553c39c431c3f8e5d95c50c53a98` |
| `src/assist_style.rs` | `60cada934ea0f0fcb3fdff96edae2ba72a565834bbd87176b0b02b3767c6f6be` |
| `src/call_panel_position.rs` | `f6969ecdd5b8666c7241fe8971d091ac303e8435b59453d88cc2d084dc3f2884` |
| `src/assist_layout.rs` | `48e1c39b139627b079298a1d2f141704e112f8e11dbe9b8d546744c7f3b05e28` |
| `src/call_panel_size.rs` | `054cce281eadb0e98e125be5c5c8246f1f830e02738c94a91720c4f6c389e6b2` |
| `src/window_policy.rs` | `338f76cdbead84547c1bb4cfa252881b1eb769bc9aad22ce03895acfdc6ec645` |
| `src/assist.rs` | `5ef36759540a149eb774e567bdad21175c3370c02597c2fd1d08b672052bbbbf` |
| `src/main.rs` | `ec9051c42c76e7f11fca88c66b7e11b68ed9f7e2cb9e6437cec646cd212bec95` |
| `Cargo.toml` | `6ce68735f51757b8806078e956956f93ab4c53ab53c8705edc29d05a0753017b` |
| `Cargo.lock` | `195bca5d95b3bfc40ff6c5d8e9b72d3eea9fc6ac33c05a1c21d2d16d7965777d` |

Verdetto statico: nessun rilievo concreto aperto; idoneo al gate di
integrazione e alla prova esplicita della preview, conservando i limiti
nativi, visivi e della condivisione indicati.
