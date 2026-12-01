# Revisione indipendente — 0.1.20

Record compilato dal coordinatore dalle risposte del revisore indipendente
`review21`, dopo la lettura finale del codice congelato. Metodo:
[Ponytail Review](../../../.agents/skills/ponytail-review/SKILL.md).
Il revisore non ha modificato il codice, eseguito Cargo o usato il desktop.

Perimetro: diff da `a6a0cf7`, chiamanti del flusso shell startup/tray/hover/
tastiera/editor/keep_open; tipografia e relativo ciclo di risorse; intero
flusso di posizione call, persistenza e geometria; coordinatore che arresta
la call nelle vere transizioni di topologia. Non è un audit di tutti i moduli.

## Casi individuati e corretti

1. Il vecchio rettangolo fisico poteva non entrare nel monitor di destinazione
   prima di ricevere il suo DPI: il gesto non attraversava mai il confine.
   `drag_rect` permette un rettangolo transitorio e il layout al DPI effettivo
   ripristina la dimensione logica. Regressione 630×1080 verso 1280×800 px.
2. Un monitor manuale ricordato ma scollegato impediva anche il recupero da
   Settings. La nuova scelta esplicita Assistant monitor azzera l'ancoraggio
   manuale; unplug e impostazione invariata conservano l'identità salvata.
   Decisione usata dal codice coperta da regressione.
3. Il doppio clic poteva spostare la finestra nella prima passata e fallire
   nella seconda dopo il DPI nuovo. Il rollback ripristinava solo metadati.
   Ora conserva e ripristina rettangoli fisici, preferenze e flag; se il
   ripristino Windows fallisce nasconde il pannello e richiede la transizione
   che arresta il lavoro. Il pannello non viene dichiarato fermo mentre resta
   su un altro monitor.
4. Errore risorse durante DPI locale: il gesto viene terminato prima della
   transizione di arresto, evitando di bloccare i successivi refresh.

Nessun rilievo concreto aperto nel perimetro letto dopo queste correzioni.
Il primo gate aveva un'asserzione troppo forte sul ritorno DIP a 144 DPI:
235 passati e un errore; corretta la tolleranza fisica entro 1 px con dimensioni
conservate. Il coordinatore ha poi completato 237 test e release su input
immutati: [evidenza e impronte](VALIDATION.json).

## Lettura UI del sorgente

| Before | After | Why |
| --- | --- | --- |
| Apertura esplicita impediva la riduzione | Timer breve e posizione reale del mouse, editor/drag/keep_open conservati | Ritorno compatto quando l'interazione termina |
| Famiglia e toni dichiarati separatamente | Famiglia condivisa, titolo 15/UI 14/corpo 16 e palette della notch | Gerarchia più discreta e uniforme |
| Dimensioni fisiche del vecchio monitor bloccavano il passaggio | Rettangolo transitorio e layout al DPI effettivo | Attraversamento verso uno schermo fisicamente più piccolo |
| Posizione su schermo assente impediva il recupero | Nuova selezione esplicita ripristina l'ancoraggio | Recupero accessibile senza fallback automatico |
| Reset fallito ripristinava soltanto metadati | Ripristino delle finestre reali e dello stato | Posizione visibile e salvata coerenti |

## Impronte lette dal revisore

```text
src/assist_overlay.rs      4820a12a3f6ee0ea3882a0d596d77ef4dd0a2b95c902a39f3564db5ea39b1687
src/call_panel_position.rs 57c53da172f38e9845f3a6fb4011babcfba553dfe1a7aa105d4cae81576ac690
src/shell.rs               aee6ba98b61ee2e1036d5d687f2ed7356f6b74cd295a5c4637eefdbed885b623
src/gfx.rs                 a7a1218f82755bb9888318ff57111a81a943105a88b1b1d2f4aabf3dc045c84f
src/assist_style.rs        db3c8301e6b62bc103a73196db299b0501c2940a549098206f6dc5b3b8202423
```

Conservati stesso HWND e politica di cattura. Nessuna modifica a microfono,
ASR o invio AI. La fascia riservata alla notch resta esclusa dal movimento:
la barra deve attraversare lo schermo sotto quella fascia.

Verdetto: sorgente idoneo a preview sperimentale dopo il gate. Non verificati
eventi nativi fra monitor, temporizzazioni reali, resa visiva, anteprima della
condivisione e risorse RAM/CPU. I test puri e i metadati del font non sono una
prova di questi comportamenti Windows.
