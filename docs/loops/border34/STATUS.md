# Pannello senza contorno chiaro, 0.1.34

6 dicembre 2026. Correzione sopra `agent/call-reader-redesign33`: cornice nativa, focus e fedeltà delle anteprime del pannello call. La superficie grafite, i lettori e la disposizione della 0.1.33 restano la base.

Nel grafite normale viene disabilitato il rendering non client DWM, azzerata l'estensione dei margini e rimosso il backdrop esteso. Il pannello mantiene la regione arrotondata reale, lo stile ridimensionabile e gli hit test esistenti. Contrasto elevato, preferenza non leggibile e altri temi conservano la policy nativa. Il focus dei pulsanti diventa una sottolineatura interna; il contrasto elevato conserva la propria cornice di focus. Non viene aggiunto un motore glass o un worker permanente.

Il controllo precedente guardava solo dentro la regione della finestra: i pixel esterni degli angoli restavano opachi e chiari nelle immagini esportate. La diagnostica ora usa BMP V5 con maschere RGBA esplicite; l'alfa viene dal vero `GetWindowRgn` / `PtInRegion`. I pixel esterni sono RGBA zero, quelli interni restano opachi e conservano i colori dipinti dalla produzione. La conversione PNG mantiene RGBA. Non si ritaglia una sagoma stimata per abbellire l'immagine.

![Lettura](../../design/border34/reader.png)

![Controlli](../../design/border34/controls.png)

## Verifica

308 test Rust e release locked/offline su input congelati, 15 render di HWND propri mai mostrati. Un verificatore indipendente ha scelto prima dell'implementazione il caso 300×320, occupato, Stop a fuoco e principale disabilitato. La vecchia esportazione viene respinta dal decoder: RGB con angoli opachi. La nuova verifica ogni pixel di BMP e PNG contro le bande della regione Win32, non solo i quattro angoli. Sottolineatura presente, vecchio riquadro di focus assente, risposta completa e selezione conservate. [Dati e hash](EVIDENCE.json), [correzioni riutilizzabili](MEMORY.json).

La prima verifica della policy osservava il risultato dopo aver chiamato direttamente il setter della diagnostica. Il revisore ha segnalato il limite: si provava il helper, non la scelta della produzione. È stata corretta per chiamare `window.update_glass()`, con i normali controlli su tema e contrasto, poi leggere `DWMWA_NCRENDERING_ENABLED`. È stato ripetuto lo stesso caso sul nuovo binario.

Nessun desktop, normale avvio, microfono, audio, servizio AI o clipboard usato. Il getter DWM osserva una finestra propria nascosta: la resa del compositore su uno schermo reale, il trascinamento e il cambio monitor non sono verificati visivamente. Nessuna nuova misura RAM o promessa di velocità della trascrizione fa parte di questa correzione.

## Riferimenti delle API

[Policy del rendering non client](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmncrenderingpolicy), [attributi DWM e lettura dello stato](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute). I riferimenti visivi Mobbin della base restano nel [ciclo precedente](../reader33/STATUS.md).

Copia installata aggiornata ad app chiusa con backup 0.1.33; hash delle impostazioni e del manifest Whisper invariati. Binario 2,748,928 byte, SHA-256 `c241f6be1df94e161a973423b6a95e5b00d19909cfaf2248ee31e27e49479440`. L'app normale non è stata avviata.
