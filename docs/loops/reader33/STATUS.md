# Call reader 0.1.33

6 dicembre 2026. Branch `agent/call-reader-redesign33`, sopra `agent/precision-latency-border32`. Target: lettura della risposta AI e della trascrizione ricevuta, con azioni manuali e Stop sempre disponibili. Controlli/setup, altri moduli e backend restano fuori dal ridisegno. [Evidenze](EVIDENCE.json) e [correzioni riutilizzabili](MEMORY.json).

## Riferimenti osservati

Due ricerche Mobbin, dodici immagini web esaminate; scelta una sola direzione: lettura sulla superficie e barre compatte. Sono riferimenti web adattati al pannello nativo Windows, senza importare immagini, codice, palette o font dei prodotti.

| Cambiamento | Evidenza osservata |
| --- | --- |
| Risposta senza riquadro interno e margini condivisi con la trascrizione | [Fireflies](https://mobbin.com/screens/615fc9cf-720a-4615-80cb-3217c6a1244d) mostra sintesi e trascrizione come lettura sulla superficie; [Amie](https://mobbin.com/screens/c660e4c0-f122-428b-949d-8980d57b4527) mostra la trascrizione senza schede per ogni blocco. |
| Stato e lingua nella barra, domanda come azione testuale | [Dialpad](https://mobbin.com/screens/8ada6545-583d-436a-b58b-5714a49967b3) concentra stato/ascolto nella fascia superiore del pannello; [Fireflies](https://mobbin.com/screens/615fc9cf-720a-4615-80cb-3217c6a1244d) usa metadati e strumenti piccoli sopra la lettura. |
| Footer con pulsante principale proporzionato e Stop secondario | [Amie](https://mobbin.com/screens/c660e4c0-f122-428b-949d-8980d57b4527) concentra l'azione nel composer basso; [Fireflies](https://mobbin.com/screens/615fc9cf-720a-4615-80cb-3217c6a1244d) mantiene i controlli in una fascia stretta. La posizione esatta e le etichette restano scelte del nostro pannello. |

La direzione non scelta mantieneva card e superfici interne separate: non è stata mescolata a questa. La grafite e la famiglia Segoe UI Variable del progetto restano in uso. Nessun nuovo colore, font, framework o worker permanente.

## Risultato nativo

La risposta usa BODY come la trascrizione; un separatore sottile le distingue. Auto non ha più un badge pieno. Domanda riletta e Stop sono azioni ghost con focus riconoscibile; Rispondi usa il font UI regolare e un ingombro più stretto. La scorciatoia esistente viene mostrata accanto al pulsante solo quando registrata, disponibile e con spazio sufficiente.

Il formato iniziale resta 560x360 DIP; la misura minima 300x320 resta valida. Espandendo il testo completo il titolo diventa «Domanda e risposta» e il comando «Solo risposta» ritorna alla vista suggerita. Stati di occupato, errore e AI spenta mantengono etichette proprie. Risposta/trascrizione complete, selezione Unicode, copia e scroll restano native.

Prima, da una precedente fixture nativa del progetto; il confronto privato consegnato in chat usa invece l'immagine allegata dall'utente, con lo stesso testo sintetico.

![Prima](../../design/reader33/before.png)
![Dopo](../../design/reader33/reader.png)
![Domanda e risposta](../../design/reader33/expanded.png)
![Misura minima occupata](../../design/reader33/minimum-busy.png)

## Verifica e limiti

306 test Rust e release locked/offline su input congelati; 15 render nativi nascosti passati. Una prima esecuzione ha incontrato il timeout di un test preesistente Stop/cleanup; la ripetizione dell'intera suite è passata senza cambiare quel test o allargarne il limite.

Due verificatori indipendenti hanno scelto casi nuovi prima della prima resa: testo completo espanso e misura minima con errore lungo, Stop a fuoco e pulsante principale disabilitato. Il primo mostrava un titolo incompleto; il secondo tagliava in alto una riga di trascrizione, difetto già esistente. Entrambi sono tornati all'implementatore e poi sono stati ricontrollati sulle stesse fixture. Nel minimo: righe finali a 0 e 25 px, glifi 17 px dentro una viewport 50 px; Stop abilitato e focus sintetico visibile, principale disabilitato. La risposta intenzionalmente lunga resta un'area scorrevole, non tutta visibile contemporaneamente.

La diagnostica misura anche rettangoli reali dei child HWND e larghezza delle didascalie GDI, comprese Configura ascolto e le etichette della domanda. La selezione completa seguita da toggle e snapshot non perde il testo originale o conserva indici obsoleti. Nessuna azione AI o audio viene accodata dal toggle.

Nessun desktop, microfono, audio reale, clipboard o normale avvio dell'app usato per queste verifiche. La composizione prima/dopo è stata catturata con un browser headless e un profilo isolato; le immagini del pannello sono render della produzione nativa. Il template di presentazione resta un artefatto locale. Alto contrasto verificato nella policy, non cambiando preferenze Windows; focus owner-draw sintetico, non tastiera fisica. DPI nativo 96: non è un collaudo di monitor reali, compositore DWM o transizioni DPI.

Copia installata 0.1.33 aggiornata ad app chiusa con backup 0.1.32; hash di impostazioni, dimensioni/posizione e manifest Whisper invariati. Binario 2.745.856 byte, SHA-256 `6060b7d5b39be7c55324b1f66c6428f4d51d7afeea0a8dea0d178a7203559959`. Non è stata avviata l’app normale.
