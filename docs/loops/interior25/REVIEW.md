# Revisione indipendente degli interni

Il revisore Design Review ha osservato prima/dopo nativi e letto il diff rispetto a 7ebe con il metodo Ponytail. Ha confermato il cambiamento degli interni: risposta su piano dedicato, corpo più grande, trascrizione subordinata, sorgente raggruppata e footer per stato.

Due rifiniture sono state corrette e ricontrollate nei render finali: campo contesto vuoto poco distinguibile e successiva intersezione del suo bordo con Dettagli. Ora il campo termina a 264 DIP, il pulsante comincia a 268; l’editor mantiene 48 DIP utili. La separazione è verificata dai test a 96/120/144/192 DPI. Fonti disabilitate restano leggibili.

Nessun altro difetto concreto osservato nel perimetro letto. Configura ascolto cambia solo vista e non accoda avvio o richiesta; Rispondi e hotkey conservano le protezioni. Stop resta disponibile durante ascolto, attesa e revisione. Le nuove brush sono possedute, validate e liberate; nessuna allocazione o I/O aggiunto al disegno.

Il coordinatore ha eseguito 262 test, build release e 14 fixture sullo stesso binario. Il revisore ha letto anche i metadati di setup e selezione; non ha rieseguito Cargo. Confronto visivo in tre iterazioni: primo render, correzione, verifica release.

Non verificati: popup mostrato, DWM sul desktop, screen reader, transizione DPI reale, call reali e consumo durante una call. I render richiesti 144/192 hanno DPI nativo 96 e valgono soltanto come geometria. Il confronto RAM riguarda tre brevi processi sintetici per versione, senza shell normale, ASR o AI; non dimostra un risparmio di memoria.
