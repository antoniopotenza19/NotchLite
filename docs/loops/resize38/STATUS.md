# Ridimensionamento e allineamenti, 0.1.38

6 dicembre 2026. La maniglia in basso a destra della vista Lettura ora avvia il ridimensionamento: il target è interno alla sagoma tonda. Il lato superiore sinistro resta fermo e le dimensioni rispettano l'area del monitor e il minimo 300 × 320 DIP. La vista Controlli mantiene la misura necessaria ai campi. Restano trascinamento del titolo, bordi sinistro/inferiore, annullamento con Esc e cambio monitor.

Durante un cambio misura non vengono copiati i vecchi pixel. Regione della finestra e posizioni dei child vengono aggiornate prima della richiesta completa di ridisegno. Una misura identica non provoca un altro SetWindowPos. Il commit della posizione avviene al rilascio, mentre Esc/perdita della cattura ripristinano il gesto precedente. I messaggi di testo/formatting dei child rimangono sincroni: questa modifica non promette una transazione grafica atomica del compositore.

Titolo, stato e lingua condividono una baseline ottenuta dalle metriche dei font reali, senza spostamenti empirici o centrature indipendenti. «Sorgente audio» e «Lingua» mantengono lo stesso font nativo e guadagnano spazio dai valori. Sono conservati acceleratori, nomi accessibili, testo completo/selezione, sorgente, consenso e Stop. Nessun nuovo framework, font, asset remoto o timer di animazione.

## Verifica

318 test e build release locked/offline su input congelati; 17 fixture native e tre render intermedi. Il verificatore indipendente ha scelto prima dell'implementazione un caso con origine negativa, posizione automatica, risposta C++ multilinea e selezione attiva. Le dimensioni passano da 560 × 360 a 820 × 520, 300 × 320, 680 × 440, 420 × 360 e 520 × 440; seguono annullamento, perdita cattura e commit. Si misurano regione reale, due editor nativi, testo/selezione, baseline GDI, alfa255 e affinità0x11. Le geometrie pure coprono DPI96/120/144/192; le fixture native usano96DPI.

[Dati](EVIDENCE.json), [correzione riutilizzabile](MEMORY.json), [direzione e alternative](DIRECTION.md). I render non sono schermate del desktop e non provano la fluidità fisica durante un trascinamento né la resa di un client di condivisione. Nessuna call, registrazione, microfono, inferenza AI o nuova misura RAM. Copia installata aggiornata alla0.1.38 dopo la chiusura da parte dell’utente. Backup0.1.37 e impronte del profilo/manifest Whisper verificati; app non avviata. [Ricevuta sintetica](INSTALL-RECEIPT.json).

## Metodo

Design Team: layout e direzione separati dalla shell; revisione indipendente con caso nuovo. UI UX Pro Max locale (nextlevelbuilder, MIT) consultato per etichette e gerarchia; suggerimenti web adattati ai controlli nativi. Metodo Unslop di Damir Sokolovsky / [heydamir/unslop](https://github.com/heydamir/unslop), CC BY4.0, adattato qui al polish Win32; nessun codice upstream introdotto nell'app. Restano licenze e attribuzioni del progetto.
