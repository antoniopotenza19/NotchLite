# Grafite, vetro e tipografia — preview 0.1.19

La direzione conserva la notch nativa e il preset Graphite. Il pannello call
usa una cornice di vetro DWM con un bordo discreto e angoli arrotondati
richiesti a Windows; trascrizione, risposta AI e controlli restano su
superfici opache. Il riferimento “liquid glass” riguarda questo trattamento
materiale: il programma non aggiunge una simulazione di rifrazione, shader,
trasparenza dell'intera finestra o animazioni decorative.

## Caratteri e colori

Notch e pannello call chiedono **Segoe UI Variable Text**, già presente nel
percorso DirectWrite della notch. Il pannello usa ora ruoli distinti:

| Ruolo call | Dimensione logica |
| --- | --- |
| Trascrizione e risposta AI | 16 DIP, normale |
| Controlli e pulsanti | 13 DIP, normale |
| Titolo | 17 DIP, semibold |
| Etichette delle due aree di lettura | 12 DIP, semibold |

I DIP vengono convertiti al DPI del monitor. Il font è di sistema: nessun
file viene scaricato o installato; GDI usa la sostituzione di sistema se la
famiglia richiesta non è disponibile. La scelta del carattere non rende
trasparente il testo.

Con Graphite il corpo call è `#171A1F`, le superfici di lettura `#21252C`,
il testo `#F0F3F6` e l'accento `#ACC6DA`. Testo secondario e bordo hanno ruoli
separati. Il bordo esterno è un dettaglio neutro; l'accento resta riservato
ad azione primaria e focus. In contrasto elevato vengono usati i colori
Windows, invece di forzare questi valori.

I preset della notch e delle pagine esistenti restano disponibili:

| Preset | Sfondo principale | Testo | Accento |
| --- | --- | --- | --- |
| Original | Nero `#000000` | Bianco `#FFFFFF` | Verde originale |
| Graphite | Grafite `#14171B` | Bianco freddo `#F0F3F6` | Azzurro tenue `#ACC6DA` |
| Midnight | Blu profondo `#11182D` | Bianco lavanda `#F3F1FF` | Lavanda `#BBA6FF` |
| Rose | Prugna scuro `#21181F` | Bianco rosato `#FFF2F7` | Rosa `#F3A4C8` |

In **Settings > Appearance**, ogni clic passa al preset successivo. Un
profilo nuovo parte da Graphite; le preferenze esistenti sono conservate.
Una chiave mancante o sconosciuta in un profilo esistente conserva Original.
Il cambio riguarda NotchLite, senza applicare temi o sfondi a Windows.
Cambiare le impostazioni durante un ascolto richiede una nuova conferma;
il semplice trascinamento del pannello non ricarica le impostazioni.

## Vetro nativo e fallback

La cornice usa le API DWM documentate per materiale transitorio, colori del
bordo e caption e preferenza di angoli arrotondati. La richiesta del vetro
richiede Graphite, Windows 11 build 22621 o successiva, composizione e
trasparenza attive, contrasto elevato disattivato e risparmio energetico
non attivo. Un dato di accessibilità o alimentazione non disponibile non
abilita il materiale. Negli altri casi si usa il pannello opaco e si
ripristinano i colori DWM di sistema.

Il testo resta leggibile sul suo fondo anche senza vetro. Un esito positivo
dell'API indica una richiesta accettata, non la resa osservata su quel PC.
Non sono aggiunti dipendenze, timer, worker o download di font. Non è stato
misurato un nuovo consumo RAM della GUI.

## Spostare e ridimensionare il pannello

Trascina il titolo **Assistente call** per spostare il pannello all'interno
del monitor scelto in **Settings > Assistant monitor**, nello spazio sotto
la notch. Il gesto non sposta automaticamente la notch o cambia monitor.
La finestra intera viene mantenuta nell'area disponibile, anche su monitor
con coordinate globali negative. Per cambiare schermo usa l'impostazione
Assistant monitor, con la normale nuova conferma del lavoro.

La posizione è ricordata in `call-panel-position.json`, con identificatore
del monitor e spostamenti relativi in DIP. Si scrive a fine gesto, non a
ogni movimento, senza ricaricare settings o riavviare trascrizione e AI.
I successivi aggiornamenti del testo non ripristinano l'ancoraggio.

Un **doppio clic sul titolo** ripristina la posizione automatica in alto a
destra. Se i pannelli non entrano nello spazio richiesto, il pannello resta
nella posizione manuale e compare un avviso. In posizione manuale può
sovrapporsi alla dashboard per scelta dell'utente; il ripristino automatico
riapplica la disposizione affiancata quando possibile.

**Ingrandisci** propone 640×900 DIP, **Compatto** 420×720 DIP; il bordo
sinistro, inferiore e l'angolo inferiore sinistro mantengono il resize.
Le dimensioni sono conservate separatamente in `call-panel-size.json` e
restano limitate allo spazio disponibile. **Non salvato** segnala un errore
nel layout: premi il pulsante per riprovare il salvataggio.

## Evidenza e limiti

La verifica è una lettura dei sorgenti e dei ruoli di stile, con test puri
di contrasto, geometria e persistenza. Il coordinatore ha completato
**233 test locali e la build release** sugli stessi sorgenti congelati;
impronte ed esiti sono nel [registro 0.1.19](loops/glass20/STATUS.md). Non sono stati aperti desktop,
finestre o dialoghi, né fatti screenshot, trascinamenti reali o prove di
condivisione per questa modifica. Contrasto dei token e geometrie non
certificano accessibilità o resa visiva dell'intera schermata.

Questa tabella è un confronto del sorgente, non di screenshot:

| Before | After | Why |
| --- | --- | --- |
| Segoe UI 15 DIP nel corpo call, 16 nel titolo | Variable Text con ruoli 16/13/17/12 DIP | Allineare il font alla notch e distinguere lettura e controlli |
| Call ancorata in alto a destra | Titolo trascinabile, posizione relativa al monitor salvata a fine gesto | Collocare il testo mantenendo attivi i provider |
| Cornice DWM senza ruoli cromatici dedicati | Bordo/caption neutri e reset ai valori di sistema nel fallback | Limitare il materiale alla cornice e rispettare le preferenze Windows |
| Finestra separata con esclusione richiesta | Stesso HWND durante il movimento, esclusione mantenuta | Conservare il perimetro di cattura senza promettere ogni client |

La protezione dalle catture è distinta dal materiale grafico: vedere
[condivisione di una finestra e limiti](SCREEN-PRIVACY.md). I dati RAM/UI e
le immagini delle versioni precedenti rimangono prove del loro scenario;
non rappresentano una schermata o un benchmark della 0.1.19.
