# Interni grafite 0.1.26

La lettura precedente metteva trascrizione e risposta sul medesimo piano; il contesto vuoto si confondeva con lo sfondo e il comando di avvio del lettore era disabilitato. La 0.1.26 dà alla risposta una superficie dedicata e corpo più grande, raggruppa sorgente e contesto e distingue le azioni prima e durante l’attività.

**Configura ascolto** apre soltanto Controlli, senza accodare conferme, avvio audio o richieste AI. I due avvii rimangono espliciti. **Rispondi** e **Ctrl+Caps** conservano le precedenti protezioni; **Stop** resta disponibile durante ascolto, attesa o revisione. Il nome completo della sorgente è disponibile in Dettagli. Nessun placeholder diventa contenuto dell’utente.

Sagoma 560×360 DIP, trascinamento, ridimensionamento, famiglia Segoe UI Variable, selezione Unicode, copia e scroll sono conservati. Le nuove superfici sono GDI con brush persistenti; non sono stati aggiunti browser, processi, timer o animazioni perpetue. L’aspetto è grafite opaco: il render non dimostra blur dello sfondo reale.

## Prove

262 test superati e build release sullo stesso sorgente congelato. Quattordici render nativi sintetici verificano lettura, inattività, elaborazione, errore, sola trascrizione, contesto vuoto/compilato, impostazioni attive e busy, identità della sorgente e configurazione senza avvio. Il lettore conserva le regressioni di selezione e scorrimento. [Gate](VALIDATION.json), [metadati](RENDERS.json), [revisione indipendente](REVIEW.md).

Tre iterazioni visive: prima implementazione; correzione della riconoscibilità del contesto e degli stati disabilitati; verifica release dopo separazione del bordo del campo da Dettagli. [Direzione](../../design/interior25/DIRECTION.md).

Il confronto dei pixel riguarda solo l’interno, escludendo contorno esterno, header e footer: documenta un cambio di composizione, senza attribuire un punteggio estetico. [Confronto](INTERIOR-CHECK.json).

La RAM mediana osservata nel breve test del solo pannello è sostanzialmente invariata: 17.195.008 contro 17.203.200 byte di working set. Campionamento ogni 5 ms, tre processi separati per versione; può perdere il picco finale. Non misura budget idle, ASR, AI o una call. [Misure complete](MEMORY.json).

La copia locale chiusa è stata aggiornata alla 0.1.26 con backup. Impostazioni, layout e profilo Whisper conservano le stesse impronte; nessuna app normale avviata. [Registro](INSTALLED.json).

## Confronto nativo

Stessa fixture, scala e dimensione; niente desktop. PNG ricavati dai pixel nativi, con sola trasparenza esterna alla regione Windows e nessun’ombra inventata.

| Prima: 0.1.25 | Dopo: 0.1.26 |
| --- | --- |
| ![Lettura precedente](../fidelity24/reference-native.png) | ![Lettura attuale](reference-native.png) |
| ![Controlli precedenti](../fidelity24/controls-native.png) | ![Controlli attuali](controls-native.png) |

Non verificati: desktop, popup reale, DWM, screen reader, transizione DPI reale o call. I render richiesti a 144/192 conservano DPI nativo 96 e valgono soltanto come geometria. Le prove audio dei cicli precedenti rimangono storiche; questo ciclo non ha avviato microfono, STT, AI o server.
