# Risposta in primo piano

Prodotto: NotchLite mostra ciò che l’altra persona dice e una risposta richiesta esplicitamente, in un pannello Windows spostabile.

Carattere: calmo, preciso, leggibile durante una conversazione.

Materia: grafite e acciaio opachi; profondità affidata a due superfici funzionali, senza promettere blur del desktop non verificato.

Momento principale: la risposta ha una superficie dedicata e testo più grande; la trascrizione resta sopra, leggibile ma secondaria. Il contesto facoltativo si riconosce come campo anche da vuoto.

Firma: scorciatoia Ctrl+Caps nel comando Rispondi, mostrata solo se registrata. Nessun indicatore audio simulato o animazione perpetua.

## Motivo della revisione

Il render 0.1.25 mostrava le due letture sul medesimo piano e il contesto vuoto confuso con lo sfondo. Il cambio dei bordi non risolveva questa gerarchia. Il concept approvato rimane intatto in `call-capsule23`; questa è una revisione degli interni mantenendo sagoma, famiglia Segoe UI Variable e scelta grafite.

## Contratto del ciclo

- 560×360 DIP iniziali; drag, resize e preferenze esistenti conservati.
- Trascrizione: etichetta 64, testo 88, altezza 52 DIP; corpo 17 e interlinea 25.
- Risposta: piano 16,148…544,296; etichetta 32,164; testo 32,188…528,288, corpo 18 e interlinea 24. Cento DIP di lettura permettono quattro righe nel caso sintetico prima di scorrere.
- Controlli: gruppo sorgente 60…176, selettori 36 DIP; contesto visibile212…264 dentro una superficie incassata; stato separato prima delle azioni.
- Inattivo: Configura ascolto apre solo le impostazioni. Nessun audio, worker AI o invio. In ascolto: Rispondi e Ctrl+Caps mantengono gli stessi controlli di consenso.
- Nel footer di Controlli, Ignora e i due avvii sono separati dallo stato attivo, che espone Stop. Busy mantiene Stop disponibile.
- Testi originali, selezione Unicode, copia, scroll e visibilità degli errori devono restare disponibili. Il nome completo della sorgente resta in Dettagli.

## Verifica

Confronto con i render nativi 0.1.25, stessa fixture e scala. Massimo tre iterazioni visive previste: primo render, correzione dopo critica indipendente, verifica sul binario release. Test geometrici a 96/120/144/192 DPI; render a DPI nativo 96 e layout richiesto 144/192 con limite esplicito. Nessun desktop, microfono, call reale o invio AI. RAM confrontata soltanto nello stesso scenario sintetico, senza estendere il risultato al consumo in call.

Metodo: Design Team e adattamento Unslop di Damir Sokolovsky, CC-BY-4.0, da https://github.com/heydamir/unslop. La guida di sviluppo locale usa Graphify come mappa AST e Ponytail per implementazione/revisione; nessuno di questi strumenti entra nel runtime.
