# Guscio call senza stile di cornice, 0.1.35

6 dicembre 2026. Branch `agent/frameless-shell35`, sopra `agent/borderless-export34`. L'utente segnala una linea ancora visibile sul pannello reale dopo la 0.1.34. La correzione precedente disabilitava il disegno DWM, ma conservava `WS_THICKFRAME`: il controllo ne richiedeva addirittura la presenza per il resize. Il render del contenuto non poteva dimostrare la scomparsa della linea del compositore.

## Cambiamento

Nel grafite normale il pannello nasce come popup senza `WS_THICKFRAME`, caption, border, dialog frame o extended edge. Non si aggiunge temporaneamente una cornice durante un gesto. La regione Win32 arrotondata rimane la sagoma del pannello; font, palette, lettori, trascrizione e AI restano quelli della 0.1.34. Contrasto elevato e altri temi conservano la variante nativa accessibile; il passaggio fra varianti aggiorna gli stili in modo persistente.

Un piccolo modulo nativo gestisce trascinamento e resize con cattura del puntatore, riutilizzando snapshot, limiti del monitor e commit esistenti. I bordi sinistro e inferiore ridimensionano il lettore; Controlli conserva la sua dimensione minima. Esc, perdita della cattura e annullamento ripristinano rettangoli, preferenza e posizione. La cattura viene rilasciata dopo aver svuotato lo stato del gesto, per evitare un rollback durante il rilascio riuscito. I movimenti intermedi non scrivono impostazioni.

Aprire Controlli o usare il comando di dimensione annulla prima il gesto attivo. Un verificatore indipendente ha trovato che il vecchio snapshot del lettore poteva sopravvivere al cambio vista: annullandolo in seguito la scheda Controlli tornava troppo bassa e tagliava i comandi. Il caso è stato riprodotto su un binario debug prima della correzione e ripetuto sulla release corretta.

## Prove e limiti

312 test Rust e release locked/offline su input congelati. Quindici fixture native nascoste. Il nuovo caso indipendente usa origine negativa e punti iniziali realmente dentro `GetWindowRgn`, confermati dal vero hit test. Verifica clamp minimo sinistro/inferiore, Esc dal child della risposta, annullamento, perdita della cattura, ripristino del pannello e della dashboard, testo e selezione integri, commit singolo al rilascio. Osserva gli stili prima, durante e dopo i gesti e simula il ritorno dalla variante ad alto contrasto.

La fixture usa i messaggi dell'app e finestre proprie mai mostrate; non cattura realmente il mouse, non legge il cursore globale, non enumera monitor reali e sostituisce le scritture di layout con un contatore. Non è una prova di mouse fisico, transizioni DPI reali o compositore visibile. I pixel del contenuto sono identici alla 0.1.34: il cambiamento riguarda il guscio della finestra, non una nuova immagine usata come dimostrazione estetica. [Evidenze](EVIDENCE.json), [memoria delle correzioni](MEMORY.json).

Nessun desktop, normale avvio, microfono, audio, servizio AI o clipboard usato. Non è stato eseguito un nuovo benchmark RAM. Nessun framework o worker permanente aggiunto.

## API

[Stili delle finestre](https://learn.microsoft.com/en-us/windows/win32/winmsg/window-styles): `WS_THICKFRAME` rappresenta un sizing border. [Frame personalizzato](https://learn.microsoft.com/en-us/windows/win32/dwm/customframe): rimuovere il frame richiede la gestione degli hit test e del movimento/ridimensionamento. Le API di cattura e i messaggi di annullamento sono usati sul solo HWND del pannello.

Copia installata aggiornata ad app chiusa con backup 0.1.34; hash delle impostazioni e del manifest Whisper invariati. Binario 2,770,944 byte, SHA-256 `4bb47f7edccc61b6d9f6fa137875e7f9d5138b1d7709246a779f492c113cf557`. L'app normale non è stata avviata.
