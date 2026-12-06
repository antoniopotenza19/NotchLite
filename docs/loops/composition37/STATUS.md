# Prova di composizione del pannello call, 0.1.37

6 dicembre 2026. **Difetto visivo ancora aperto.** L'utente riferisce una cornice rettangolare esterna alla sagoma tonda di Assistente call, presente anche da fermo. Le verifiche della 0.1.36 non riproducevano il compositore sullo schermo: stili senza cornice, pixel interni e alfa delle anteprime non provavano l'assenza del rettangolo reale.

## Modifica circoscritta

Il normale pannello grafite usa una variante Win32 `WS_EX_LAYERED`, con `SetLayeredWindowAttributes` e alfa uniforme 255. Non usa color key, input trasparenti, aggiornamento manuale dell'intero bitmap o timer aggiuntivi. Restano sagoma `GetWindowRgn`, painter GDI, child nativi, font, layout, sorgente e backend della 0.1.36. La variante nativa ad alto contrasto rilascia il bit layered e il ritorno alla grafite lo ripristina.

È un percorso di composizione alternativo, **non una cura del contorno già dimostrata**. La documentazione Microsoft specifica che la pittura viene ancora reindirizzata in memoria fuori schermo; non garantisce che una qualsiasi ombra o superficie rettangolare del compositore scompaia.

Alfa e affinità dalla cattura vengono inizializzati prima della prima visualizzazione. Nella variante normale stratificata la lettura deve confermare `WDA_EXCLUDEFROMCAPTURE`. Una transizione di stile annulla prima il gesto attivo. Il helper condiviso marca la presentazione come non pronta, revoca/nasconde la finestra e ferma l'ascolto se fallisce: il guard di visualizzazione impedisce che una successiva disposizione periodica la esponga. L'applicazione autonoma della policy da parte del manager conserva la sua classificazione precedente di Set accettato/readback facoltativo; la verifica stretta descritta riguarda il percorso condiviso di composizione e i passaggi provati.

## Evidenza

313 test Rust e release locked/offline su input congelati; 17 fixture native nascoste. Caso indipendente selezionato prima della modifica: alfa/readback reali, resize e passaggio Lettura→Controlli→fallback alto contrasto simulato→grafite. Nelle fasi normali sono letti bit layered, alfa 255, soli flag `LWA_ALPHA`, affinità 0x11 e regione tonda. Restano verificati dati completi, selezione, font dei campi, Stop, rollback e commit della shell. [Dati e limiti](EVIDENCE.json), [correzione riutilizzabile](MEMORY.json).

Tutte le 17 immagini del contenuto sono identiche alla 0.1.36. Non vengono mostrate come un nuovo prima/dopo che dimostri la scomparsa della cornice. I bounds estesi DWM della fixture coincidono con quelli del suo HWND; ciò non misura le ombre o la resa fisica. Nessun desktop, normale avvio, microfono, audio, servizio AI, clipboard o cursore reale usato per queste prove. Nessuna nuova misura RAM o promessa di risparmio delle risorse.

La chiusura del difetto richiede il riscontro sul pannello reale, preferibilmente un ritaglio da fermo senza testo della call se il rettangolo persiste. Nessuna nuova integrazione Plip/Atticus o Parakeet è stata approvata o introdotta da questa modifica.

## Fonti primarie

[Layered windows e redirezione della pittura](https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features#layered-windows), [SetLayeredWindowAttributes](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setlayeredwindowattributes), [GetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowdisplayaffinity), [SetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity). Le letture API non costituiscono una prova di un particolare client di condivisione schermo.

Copia installata aggiornata ad app chiusa con backup 0.1.36 e impronte del profilo/manifest Whisper invariate. Binario 2787328 byte, SHA-256 `757a90e9cf932024632293b2c6703f093829d6587d9abc06b069136f56749fde`. Collegamenti esistenti verificati verso questa copia, senza aprirli. L’app non è stata avviata normalmente.
