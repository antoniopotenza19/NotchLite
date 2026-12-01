# Pannello call 0.1.25 — fedeltà grafite

La lettura precedente mostrava scrollbar chiare, interlinea fitta e dettagli diversi dal riferimento approvato. Controlli usava un modulo alto separato. Questo ciclo allinea entrambe le viste alla stessa superficie grafite: 560×360 DIP iniziali, margini di 24 DIP e comandi di 40 DIP.

Il riferimento resta [il concept originale](../../design/call-capsule23/approved-concept.png). Non è stato ridisegnato per adattarlo al codice. La lettura mantiene Trascrizione, Risposta suggerita, Stop e Rispondi; la scorciatoia ha un keycap delineato. Sorgente, lingua, contesto e avvio esplicito rimangono in Controlli. Dettagli rende accessibili stato completo e diagnostica nello stesso pannello. Il lettore conserva selezione, copia e scorrimento della cronologia.

I testi sono disegnati da RichEdit di Windows, caricato soltanto creando il pannello call; non vengono aggiunti browser, processi o servizi UI. Il profilo ASR, il motore AI e il protocollo di consenso non cambiano. Le descrizioni dell’ambito sono più brevi; l’identità esatta resta nel selettore della sorgente.

La cornice DWM in grafite richiede `DWMWA_COLOR_NONE` anche quando il backdrop non è disponibile: il fallback opaco non ripristina il bordo chiaro di sistema. Contrasto elevato e impostazione di contrasto non leggibile mantengono il comportamento Windows. È un attributo supportato da Windows 11; su sistemi non compatibili la richiesta è facoltativa. Il sottile contorno grafite del painter rimane distinto dalla cornice di sistema. [Documentazione Microsoft](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute).

## Prova visiva riproducibile, senza desktop

`notchlite.exe --call-render-check --output-file C:\percorso\nuovo.bmp --dpi 96 --state reference` crea unicamente una finestra sintetica nascosta, usando lo stesso layout, controlli e painter della produzione. Non legge altre finestre, non acquisisce lo schermo e non registra hotkey globali. Non carica impostazioni dell’app, audio, STT, AI o server. Legge preferenze native Windows per font, contrasto e materiale della propria finestra. Il file deve essere nuovo e su un percorso assoluto di unità Windows; UNC, prefissi dispositivo e alternate stream sono respinti prima dell’I/O.

Stati: `reference`, `idle`, `busy`, `controls`, `details`, `selection`. Quest’ultimo verifica direttamente i lettori nativi con testo pubblico sintetico; non usa gli appunti. Il JSON accanto al bitmap registra geometria, DPI nativo, font risolti e risultati. I DPI 144/192 richiesti a una finestra nativamente a 96 verificano geometria, non una transizione tra monitor reali.

Il render in memoria non include l’ombra DWM. Il bordo della regione Windows e la rasterizzazione GDI possono differire dal concept prodotto con Pillow. Non costituisce prova di pixel identici, trascinamento reale, menu popup su desktop, accessibilità con screen reader, condivisione schermo o funzionamento Teams/Discord. Le prove audio dei cicli precedenti restano storiche; non sono state ripetute per modificare l’aspetto.

Risultati di build, rendering e revisione sono registrati accanto a questo file. L’installazione locale è un passaggio distinto e richiede che la copia in uso sia chiusa; il pacchetto non la chiude automaticamente.

## Esito

261 test superati, build release e otto fixture native sul medesimo binario. Il controllo dei bordi dei selettori chiusi conta 659 pixel chiari nel baseline e zero nella versione corrente. La regressione nativa verifica anche il nome completo della sorgente dopo un cambio della sola chiave selezionata. [Verifiche](VALIDATION.json), [render e metadati](RENDERS.json), [revisione](REVIEW.md).

La copia locale chiusa è stata aggiornata alla 0.1.25 con backup verificato. Impostazioni, layout e profilo Whisper sono rimasti identici; nessuna app normale è stata avviata. [Registro di installazione](INSTALLED.json).

Immagini di controlli reali, renderizzati in memoria con testo sintetico. La trasparenza PNG rimuove soltanto lo sfondo esterno alla stessa regione Win32; i pixel del pannello non vengono ritoccati. Nessuna ombra DWM è stata aggiunta.

![Lettura nativa](reference-native.png)

![Controlli nativi](controls-native.png)
