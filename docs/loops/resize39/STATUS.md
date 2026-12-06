# Lettura stabile durante il resize,0.1.39

6 dicembre2026. Due cicli circoscritti sul pannello call, con Design Team, UI UX Pro Max e Unslop. Si conserva il foglio grafite già scelto. La manipolazione resta diretta: nessuna inerzia, animazione decorativa, nuova dipendenza o font.

Il resize confronta i rettangoli effettivi dei child e le brevi etichette del chrome prima di modificarli; evita inoltre cambi di visibilità/abilitazione già corretti. I campi editabili e i lettori conservano le proprie regole di sostituzione del contenuto. Rimossi due passaggi di posizionamento duplicati della shell. Il confronto dei rettangoli non ottimizza ogni caso del COMBOBOX chiuso, il cui HWND non rappresenta l'intera altezza richiesta al dropdown: il caso prestazionale qui riguarda la Lettura.

Entrambi i lettori usano viewport su righe complete, evitando la striscia di testo tagliata al minimo. Nella disposizione preparata per il resize si usa EM_SETRECTNP: [Microsoft documenta che imposta il rettangolo senza ridisegnare autonomamente l'editor](https://learn.microsoft.com/en-us/windows/win32/controls/em-setrectnp). Resta il ridisegno completo richiesto dalla shell dopo regione e layout; non è una garanzia di transazione atomica del compositore.

Secondo ciclo: un caso nuovo ha mostrato che il fondo della risposta rimaneva fuori dal viewport dopo una riduzione, con ultima riga a y144 e viewport alto72. Ora un lettore già scorso fino alla fine mantiene la fine visibile; il testo a metà conserva la propria ancora. Il codice riusa il riconoscimento del fondo e lo scorrimento nativi esistenti, senza cambiare selezione o contenuto.

## Riscontri

318 test e release locked/offline su input congelati;17 fixture native, tre render intermedi e revisione indipendente. Caso nuovo scelto prima delle modifiche: origine negativa,40 righe Unicode, selezione UTF16, scroll intermedio, otto cambi misura alle soglie419/420/499/500 e32 eventi duplicati. I duplicati passano da32 scritture WM_SETTEXT a zero messaggi di mutazione osservati. Gli otto cambi passano da120 a84 richieste di posizione child e da32 a7 scritture di etichette. Le16 formattazioni con ridisegno proprio diventano zero, sostituite da13 aggiornamenti senza ridisegno proprio. Le letture di stato/coordinate rimangono: questi numeri non misurano il lavoro totale, FPS, latenza o RAM.

Il caso vicino al fondo passa da560×440 a300×320,560×440,300×360 e560×440 senza iniettare altri scroll dal test. L'ultima riga resta visibile; scroll nativo792→888→792→840→792. Testo e selezione restano integri. Le prove precedenti su sagoma, alfa255, policy0x11, Stop, rollback e commit restano superate.

Durante la verifica sono stati corretti due oracoli diagnostici: WM_GETFONT può essere nullo nel RichEdit, e la selezione Unicode può restituire un font di fallback che non descrive tutta la riga. L'accettazione finale misura le righe native tramite origini EM_POSFROMCHAR adiacenti e confronta separatamente i pixel ASCII dei render. Non si dichiara una verifica universale dell'inchiostro dei glifi Unicode.

[Dati](EVIDENCE.json), [caso indipendente](INDEPENDENT-CASE.json), [ricevuta](INDEPENDENT-RECEIPT.json), [caso vicino al fondo](INDEPENDENT-TAIL.json), [revisione sorgenti](INDEPENDENT-SOURCE-REVIEW.json), [correzione riutilizzabile](MEMORY.json), [direzione e alternative](DIRECTION.md). I conteggi osservano messaggi selezionati su HWND propri mai mostrati. Le immagini sono render sintetici in memoria. Nessun desktop, normale avvio, call, microfono, audio o inferenza AI. Fluidità fisica e compatibilità di un client reale di condivisione rimangono da confermare nell'uso normale. Geometria pura verificata ai DPI96/120/144/192; fixture native a96DPI.

## Provenienza e consegna

UI UX Pro Max locale (nextlevelbuilder, MIT) per la decisione sul movimento. Metodo Unslop di Damir Sokolovsky / [heydamir/unslop](https://github.com/heydamir/unslop), CC BY4.0, adattato al polish Win32; nessun codice upstream introdotto nell'app. I notice del progetto restano conservati.

Copia installata aggiornata alla0.1.39 ad app chiusa, con backup0.1.38 e impronte del profilo/manifest Whisper invariate; nessun normale avvio. [Ricevuta](INSTALL-RECEIPT.json). La distribuzione portatile contiene guida e confronto offline con identico codice C++ sintetico al minimo.
