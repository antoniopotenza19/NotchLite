# NotchLite .38 — intestazione e descrittori dei campi

Analisi del componente esistente; nessun redesign generale. Esaminati i render nativi .37 `response.png` e `controls.png`, layout e painter. Un'immagine nascosta non prova il compositore né il focus reale.

## Audit circoscritto

Titolo, stato e lingua usano tre modalità di posizionamento: il titolo è spostato di −3 DIP, lo stato è uno STATIC allineato in alto, Auto usa centratura verticale in 24 DIP. Le altezze diverse dei font trasformano rettangoli apparentemente allineati in baseline differenti. La barra del lettore è inoltre 4 DIP più alta della configurazione, pur avendo gli stessi contenuti. Nei campi, Sorgente e Lingua hanno già stesso font e quota; il vuoto di soli 2 DIP prima dei valori li rende compressi. Gli acceleratori sottolineati possono sembrare collegamenti, ma non vanno cancellati.

Unslop: situazione da polish locale. Segnali pertinenti: piccoli aggiustamenti isolati di posizione, allineamenti non condivisi, ritmo tra etichetta e campo. Non risultano necessari nuovi materiali, immagini, colori o font.

## Due direzioni

**A — Una riga di strumenti, scelta.** Intestazione con rettangoli di riferimento comuni da y8 a y40 e baseline testuale a 28 DIP in ogni stato e vista. Titolo 16 semibold; stato e lingua 13. I font restano diversi per gerarchia, la baseline è comune. I tre comandi restano target 32×32. Le colonne responsive attuali si conservano; Auto parte dal bordo sinistro del suo slot. I descrittori dei campi salgono a y60–78; valori ancora y84–124: ora hanno 6 DIP di respiro.

**B — Titolo sopra, metadati sotto.** Titolo e strumenti a y8–40; stato e lingua su una seconda riga prima del contenuto. Riduce la necessità di adattare la larghezza, ma sottrae almeno 20–24 DIP al lettore basso 300×320 e sposta i campi nei Controlli minimi 520×440. Non è coerente con la capsula sottile già scelta; scartata.

## Indicazioni a chi dipinge

- Il layout fornisce slot e `baseline`, non una correzione empirica per un particolare font. Il painter misura `TEXTMETRIC` del font selezionato e usa la stessa baseline fisica per titolo, stato, lingua. Togliere −3 DIP e la centratura verticale indipendente. Per lo STATIC visibile conservare HWND/nome nativo e posizionare `top = baseline − tmAscent`, altezza sufficiente al font; non sostituire accessibilità con sola grafica.
- Il punto di ascolto resta distinguibile mediante punto + parola. Centro verticale del punto e degli strumenti: y24 DIP. Nessun nuovo badge o riquadro.
- `Sorgente` e `Lingua`: stesso font etichetta 13 medium, stessa quota, maiuscola iniziale, nessun segno finale, `&` per gli acceleratori conservati. La normale politica Windows può nascondere le sottolineature fino ad Alt, senza rimuovere mnemonici o etichette.
- Microcopy facoltativo: usare «Contesto» e «Termini» come descrittori; limite/byte e indicazione facoltativa restano metadati separati o secondari. Non cambiare validazione o nascondere il limite. Questa eventuale scelta compete al coordinatore del testo, non alla patch di layout.

## Metodo e prova

Letti Design Team canonico, art direction/direction rules già applicati, Unslop adattato e originale con `references/signs.md`. Pro Max locale eseguito: `python -B .../vendor/nextlevelbuilder/ui-ux-pro-max/scripts/search.py 'form labels baseline alignment consistency header typography' --domain ux -n 3 --json`. Il catalogo restituisce etichette associate, feedback d'invio e nomi accessibili: sostiene conservare i controlli nativi. Non risolve le metriche Win32; quelle vanno provate sui font effettivi. Le raccomandazioni web/ARIA non vengono trasferite letteralmente al GDI.

Verificatore indipendente: baseline GDI effettive a larghezze 300/420/520/560, Sorgente e Lingua alla stessa baseline a 520, testo e Stop leggibili, campi bloccati durante attività. Il coordinatore esegue build e fixture native; qui si cambiano solo layout e token. Manteniamo grafite, font Segoe esistenti, shell .37, geometria del lettore e dei campi, selezione, sorgente e consenso.

Prodotto: assistente per leggere trascrizione e risposta durante una call. Carattere: quieto, esatto, leggibile. Mondo: appunti tecnici su un foglio grafite. Enfasi: testo della risposta, una sola azione primaria. Firma: punto di ascolto più parola, mantenuto stabile.
