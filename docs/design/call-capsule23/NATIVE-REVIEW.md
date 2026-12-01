# Revisione indipendente del pannello nativo

Il revisore `capsule_review23` ha confrontato il codice con il concept
approvato dall'utente: superficie grafite 560×360 DIP, raggio 28, testata
compatta, due sezioni testuali e Rispondi/Stop come azioni di lettura.
Il PNG è stato osservato come proposta grafica, non come schermata dell'app.
Metodo: Design Team e Ponytail Review del progetto. Il revisore non ha
prodotto il concept né modificato il codice del prodotto.

## Esito e perimetro

**Nessun difetto concreto aperto nel perimetro letto**, dopo la correzione
del feedback di elaborazione descritta sotto. Il sorgente è adatto alla
preview sperimentale, subordinatamente al gate del coordinatore.

Sono stati letti layout e chiamanti, risorse/font GDI, regione della finestra,
Controlli temporaneo, cambio vista, drag/resize/cancel, DPI, selezione del
testo, Stop, hotkey, lingua effettiva e percorsi dei controlli rimossi.
L'applicazione resta una finestra separata dello stesso processo e dello
stesso HWND; il redesign non modifica la politica di cattura.

Nessun Cargo, finestra, desktop, clipboard, audio o richiesta AI eseguiti
dal revisore. Test/build e prove audio appartengono al coordinatore.

## Rilievo individuato e corretto

Il nuovo stato lettura concedeva solo 68/76 DIP allo stato, ma vi scriveva
l'intera frase concatenata della versione alta. Dopo una prima risposta,
una seconda richiesta manteneva il vecchio testo nella risposta e
disabilitava Rispondi: l'elaborazione era indicata soltanto nel provider
nascosto e nella parte di stato tagliata.

La correzione verificata nel sorgente usa stato breve Ascolto/Spento/
Interrotto, caption del comando ricavata dai flag reali e label della
risposta aggiornata anche quando la registrazione hotkey non cambia.
Attendi… resta quindi visibile mentre il vecchio testo è conservato.
La nuova regressione usa il caso seconda richiesta con risposta precedente
e il successivo arresto audio. I dettagli restano in Controlli.

## Confronto con il brief

| Before | After | Why |
| --- | --- | --- |
| Preset 420×720, due card interne e più righe di azioni | Preset 560×360, una superficie con divisore singolo e Rispondi/Stop | Proporzioni e gerarchia coerenti con il concept scelto |
| Richiesta degli angoli DWM senza sagoma propria | HRGN arrotondata sulla finestra esistente, aggiornata con dimensioni/DPI | Contorno definito anche nel fallback senza materiale |
| Configurazione e lettura con stessa altezza minima | Controlli proiettato a un'altezza maggiore senza salvare quella misura come preferenza lettura | Leggibilità del form e ritorno al pannello compatto |
| Profilo linguistico implicito | Chip usa il valore effettivo della sessione; prima dell'avvio mostra la scelta reale | Non rappresentare Auto come valore decorativo o indovinato |
| Pulsante disabilitato con vecchia risposta e nessun motivo leggibile | Attendi… e stato della risposta coerenti con pending/task/Stop | Distinguere elaborazione, ascolto spento e AI disattivata |
| Riassumi, traduzioni ed esportazione presenti | Controlli nativi e relativi percorsi rimossi | Rispetto della richiesta di una sola azione AI |

## Controlli del sorgente

- La geometria mantiene le aree di testo nella superficie e separa Stop e
  Rispondi; la testata adatta titolo e spazi ai formati più stretti. Le
  regressioni coprono taglie e DPI; non sono prove di rendering Windows.
- WM_NCCALCSIZE rende il client coincidente con la finestra, evitando che
  il vecchio inset del thick frame consumi il nuovo formato compatto.
- La regione è creata solo quando dimensioni/DPI cambiano. La chiave viene
  aggiornata prima della chiamata che può rientrare; in caso di fallimento
  la regione viene eliminata e la chiave ripristinata. Dopo successo la
  proprietà passa a Windows, senza una DeleteObject duplicata.
- Controlli usa una proiezione della preferenza di lettura; modifica della
  vista e clamp non salvano automaticamente l'altezza temporanea. Le
  preferenze personalizzate sono conservate; solo il vecchio factory preset
  migra nel loader. Il coordinatore può applicare il formato approvato
  all'installazione dell'utente con un backup separato.
- Stop rimane raggiungibile in lettura e in configurazione. Il cambio vista
  non attiva ascolto o invio AI. Il testo selezionato e la scorciatoia restano
  nel flusso esistente; i comandi dismessi non costruiscono azioni native.
- Font e brush vengono sostituiti dopo il distacco degli HFONT dai figli;
  il contrasto elevato usa gli inchiostri e i fondi di sistema. La resa del
  materiale traslucido non è misurata dal contrasto dei soli token opachi.

## Limiti

`not_verified`: resa della finestra nativa, antialias del contorno, ombra e
materiale DWM, font concretamente rasterizzato, scroll/copia, focus,
ordinamento degli eventi Win32, Esc e DPI fra monitor, accessibilità con
lettore di schermo e condivisione reale. Il concept approvato non dimostra
questi comportamenti. Nessuna misura RAM/CPU di questo layout.

La caption disabilitata «Avvia ascolto» indica il requisito mancante; non
riassegna l'azione a un avvio implicito. Per avviare rimane necessario
Controlli e la conferma della sorgente/modalità. Un testo puramente
dichiarativo è un possibile ritocco futuro, non un blocco del codice.

Le prove numeriche del percorso audio del coordinatore non sono prove di
call reale, accuratezza ASR o estetica. Non viene attribuita al revisore
una loro esecuzione.

## Impronte dei file letti

```text
src/assist_overlay.rs 77db6693faf814cc48988769c41c3b9ce2fb09341b2a26836e6db759cf3cfc96
src/assist_layout.rs 24884509cad4f42a9d81b04d2d2be4069264f9e8ec69e60b5df16502f55d7250
src/assist_style.rs 865a4c24fd1a64b06b5ec697a5386295a75b5fac39d533b8badc2a320951d006
src/call_panel_size.rs 5cd42c6092de89d7b72b56176b80ee8cea45c11c40b80689dadd5f62715a560a
src/call_session.rs 4b4ffa3191ed5a49ed3d317aebfebca771f4194fbdb6013a44656b36e4c9b018
src/assist.rs 2609c3157858166f852b7eb6c7a99c37a9270bb826061be6581d31ce38960120
```

Conferma del coordinatore: gate finale `native_round2` completato sugli input congelati, **251 test e build release passati**. Nessuna prova della GUI nativa implicata.

Il successivo fix del PCM debole in CallSession è coperto dalla [review audio separata](../../loops/audio23/QUIET-REVIEW.md). Le impronte sopra conservano il punto di review nativa 0.1.23; le impronte finali 0.1.24 e i 256 test sono nel [record finale](../../loops/capsule23/VALIDATION.json). Nessuna nuova osservazione del desktop implicata.
