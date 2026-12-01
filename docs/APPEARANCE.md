# Assistente call grafite — 0.1.24

La forma approvata è una superficie orizzontale **560×360 DIP**, con angoli
28 DIP applicati al contorno della finestra vera. Testata 56 DIP, stato e lingua
effettiva; due aree di testo senza card annidate, separate da una linea.
La lettura mostra **Rispondi** e **Stop**. Riassumi, Esporta e traduzioni sono
stati rimossi dalla UI. Controlli, dimensioni e chiusura sono nella testata.

Il font rimane Segoe UI Variable Text come la notch. Corpo grafite `#14171B`,
testo `#F0F3F6`, secondario `#ADB6C1`, accento `#ACC6DA`. Editor opachi sullo
stesso fondo; materiale DWM nella cornice sui sistemi supportati, fallback
opaco e colori Windows in contrasto elevato. Nessun nuovo browser incorporato,
shader, font scaricato, thread di blur o animazione permanente.

La sagoma usa una regione GDI della stessa finestra. Si ricrea soltanto al
cambio di dimensione/DPI, con gestione dell’ownership. La richiesta Windows
di esclusione dalle catture è conservata: [limiti](SCREEN-PRIVACY.md).

## Usarla

- Trascina la testata anche tra monitor, mantenendo la fascia della notch.
- Il comando dimensioni propone lettura normale/ingrandita; i bordi consentono
  il resize. Il formato minimo è 300×320 DIP. **Esc** annulla il gesto.
- I tre punti aprono **Controlli**, temporaneamente almeno 420×560 DIP. Questo
  non riscrive misura o posizione della lettura. Se l’area utile non basta,
  sposta il pannello su uno schermo più grande.
- **Trascrivi + AI** abilita Rispondi/Ctrl+Caps; Trascrivi lascia l’AI spenta.
  Attesa, AI spenta e audio interrotto hanno feedback esplicito. Stop è presente.
- La selezione resta quando il prefisso del testo è invariato e sospende il
  segui-coda. Testo sostituito o tagliato può cancellare la selezione.

La notch in alto conserva la riduzione automatica del ciclo precedente,
l’apertura al passaggio/clic e le protezioni durante editor o trascinamento.
La variante pillola 56 DIP mostrata tra gli studi non è implementata.

## Evidenza visiva

![Concept approvato: dati fissi di esempio](design/call-capsule23/approved-concept.png)

Questa immagine è un concept disegnato headless, non uno screenshot del
programma. [Direzione](design/call-capsule23/DIRECTION.md),
[review nativa indipendente](design/call-capsule23/NATIVE-REVIEW.md).
La UI è implementata e compilata; resa GDI/HRGN, scrollbar, interlinea,
focus, input, DPI reali e condivisione non sono stati osservati sul desktop.
Non viene dichiarata fedeltà pixel per pixel o un nuovo benchmark RAM/CPU.

[Build, prove audio e limiti](loops/capsule23/STATUS.md).
La direzione già scelta dall’utente è stata sviluppata con il Design Team e
la guida Emil Design Engineering, preservando la palette grafite approvata.
