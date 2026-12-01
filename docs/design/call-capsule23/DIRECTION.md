# Assistente call — superficie grafite e capsula, proposta 23

**Stato: concept approvato dall’utente e tradotto nella UI nativa 0.1.24.**
Il PNG resta una proposta disegnata, non uno screenshot della nuova app. L'utente ha
identificato il pannello Assistente call come il riquadro di cui non gradisce
l'estetica. Non è stato osservato il desktop né una schermata dell'app attuale.
Le osservazioni sulla versione precedente sono ricavate dal suo codice.

## Direzione scelta per la proposta

| Decisione | Regola |
| --- | --- |
| Primo sguardo | Leggere la domanda e la risposta; riconoscere subito stato audio e lingua |
| Composizione | Una superficie, due sezioni testuali e un'unica divisione sottile; nessuna card dentro la card |
| Forma | Lettura predefinita 560×360 DIP, raggio esterno 28 DIP, testata 56 DIP; contenuto più orizzontale del precedente 420×720 |
| Vista compatta | Azione manuale; pillola 560×56 con Ascolto, lingua, Rispondi e Stop visibili |
| Carattere | Segoe UI Variable Text come la notch; titolo 14 semibold, domanda 17, risposta 16, label 12, interlinea 24 |
| Grafite | Corpo #14171B, superficie #20242B, testo #F0F3F6, secondario #ADB6C1, accento #ACC6DA |
| Enfasi | Accento chiaro per Rispondi e il riferimento alla risposta; Stop resta leggibile ma non compete con il testo |
| Stato | Punto rosso accompagnato da Ascolto; chip Auto è sempre un valore reale della sessione, mai decorazione |
| Strumenti | Menu con Sorgente audio, Lingua e Contesto AI; nessuna azione AI secondaria |
| Materiale | Bordo leggero e profondità neutra; il fallback di lettura resta opaco. Il concept non simula rifrazione o shader |
| Input | Testata come presa; resize dal bordo; tastiera, selezione del testo e Stop conservano le proprie azioni |
| Movimento | Nessun pulse o waveform decorativo; trascinamento nativo continuo, transizioni facoltative e ridotte |

La direzione cambia proporzioni e struttura. Una semplice smussatura del
rettangolo esistente non risolverebbe la gerarchia e le due righe di pulsanti.
Non si propone un'altra famiglia di font né una nuova palette per Windows.

## Gerarchia dei controlli

La vista lettura contiene soltanto **Rispondi** come azione AI e **Stop** come
comando operativo sempre raggiungibile. La scorciatoia Ctrl+Caps resta
accanto a Rispondi nello stato ampio. Tre punti aprono la configurazione.
Il chevron è un cambio di vista manuale; non significa minimizzare o
nascondere l'indicatore durante la cattura. Chiudi deve interrompere il lavoro.

La richiesta AI rimane esplicita: il concept non trasforma l'arrivo di testo,
il cambio lingua o il passaggio alla vista compatta in un invio automatico.
Stop conserva il testo; una ripartenza reale richiede il flusso di conferma.
Il mockup usa una domanda fissa IT/EN in C++ e una risposta fissa di esempio.
Il chip Auto non prova un riconoscimento automatico eseguito.

## Contenuto lungo e stati

- Domanda e risposta hanno aree indipendenti scorrevoli. La vista iniziale
  mette in evidenza la parte recente senza aumentare la finestra a ogni frase.
- Un'espansione manuale può concedere più altezza al testo; la posizione e la
  dimensione richieste dall'utente non vanno perse al cambio della vista.
- Durante la generazione, Rispondi è disabilitato e il suo stato deve essere
  comprensibile; Stop resta accessibile. Nessuna percentuale inventata.
- Ascolto spento, avvio, nessun segnale, errore ASR e AI in preparazione devono
  usare messaggi brevi nel medesimo luogo, senza spostare i blocchi di lettura.
- Il menu è fuori dal percorso di lettura. Non si aggiungono diagnostiche
  tecniche permanenti, timer numerici o una barra di strumenti sotto ogni pane.

## Trasferimento alla UI nativa

Queste sono condizioni di implementazione, non funzionalità già provate:

1. L'attuale `SizeDip::valid` richiede almeno 480 DIP d'altezza; la pagina
   Controlli ha a sua volta un layout più alto. La vista lettura compatta va
   distinta dall'altezza del foglio Controlli prima di abbassare il minimo.
   Non basta cambiare il valore predefinito da 720 a 360.
2. La sagoma deve essere arrotondata sulla finestra di primo livello anche
   con materiale DWM disattivato. La sola richiesta degli angoli DWM o il
   disegno di card interne non dimostra l'effettivo contorno.
3. Riutilizzare gli editor e i font nativi, eliminando cornici annidate. La
   regione di lettura può avere il medesimo fondo del corpo e mantenere
   selezione, tastiera e scorrimento. Le barre standard restano un limite da
   verificare nella resa; non si giustifica un browser incorporato.
4. Conservare stesso HWND, affinità di cattura e ciclo Stop/revoca già presente.
   Il cambio di vista non deve sospendere il testo né perdere il segnale di
   ascolto visibile. Nessuna promessa di esclusione universale dalla cattura.
5. Lingua e sorgente devono rispecchiare la sessione effettiva. Se non possono
   cambiare durante l'ascolto, il chip apre i controlli con tale vincolo chiaro.
6. Usare painting guidato dagli eventi e le risorse condivise. Il concept non
   richiede shader, immagini di sfondo, thread di blur o un'animazione continua.
7. Definire la larghezza minima in base a testata e azioni. Sotto 420 DIP
   nascondere la scorciatoia visuale prima del testo dei comandi; lingua e Stop
   devono rimanere identificabili. Il mockup non certifica un layout nativo
   piccolo, con DPI misti o contenuto lungo.

## Prove prodotte

- `preview.html`: HTML autonomo con soli stati locali di proposta. Non apre
  dispositivi e non invia richieste AI. Non è stato aperto in un browser.
- `tokens.json`: misure, palette e contenuto fittizio comuni al concept.
- `tools/render-call-concept23.py`: PNG originali disegnati headless con
  Pillow e il font di sistema. Nessun font distribuito o scaricato.
- PNG lettura e compatta: 1200×820 ciascuno, ispezionati come immagini locali.
  Manifesto con hash nel percorso di output. Non sono screenshot dell'app.
- `CONTRAST.json`: coppie sRGB delle superfici opache, senza dichiarazione di
  conformità completa, usabilità o preferenza dell'utente.

Comando di riproduzione, con una cartella di output scelta esplicitamente:

```powershell
python tools/render-call-concept23.py --output-dir <cartella-output>
```

La proposta è una sola direzione con due stati, non due temi. La scelta
dell'utente e una successiva implementazione nativa restano distinte dal
render del concept. Nessun test Cargo o benchmark RAM è stato eseguito qui.

## Lettura prima/dopo del sorgente

| Before | After proposto | Why |
| --- | --- | --- |
| Box predefinito 420×720 DIP | Lettura 560×360, espansione manuale | Ridurre il blocco vuoto e lasciare più spazio al lavoro |
| Campi e card con contorni propri | Due voci su un unico fondo, una separazione | Il testo determina la struttura anziché i rettangoli |
| Due righe di azioni nella lettura | Rispondi e Stop stabili; configurazione in menu | Rendere riconoscibili le azioni durante la call |
| Lingua nel modulo di configurazione | Auto visibile accanto allo stato | Ridurre il rischio di non accorgersi della lingua corrente |
| Nessuna sagoma nativa osservata | Contorno proposto esplicito, verifica nativa richiesta | Non confondere gli attributi richiesti con il risultato visto |

Scheda compilata con il metodo Design Team e i ruoli colore del progetto.
La review qui è un autocontrollo del concept, non una revisione indipendente.
