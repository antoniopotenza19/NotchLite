# Grafite, vetro e pannello spostabile — 0.1.19

Branch `agent/graphite-floating-panel`, base `agent/output-audio-capture`.
La richiesta è un aspetto liquid-glass in grafite, caratteri coerenti e
pannello della trascrizione spostabile, mantenendo l'esclusione dalle catture.
La direzione visiva è calma e precisa: lettura opaca, cornice vetro nativa,
nessuna animazione aggiunta. Il compito principale resta leggere testo e
risposta durante una call, inviare con Rispondi/Ctrl+Caps Lock e poter fermare.

## Audit del sorgente e interventi

Nessuna schermata renderizzata è stata osservata: il vincolo dell'utente
è non utilizzare il desktop. Questa è una revisione del codice, non una
valutazione visiva o una misura di usabilità.

| Before | After | Why |
| --- | --- | --- |
| Segoe UI15 nel pannello, Variable Text nella notch | Stessa famiglia Segoe UI Variable Text; fallback di sistema | Coerenza senza distribuire o scaricare font |
| Stesso carattere per testo e comandi | Corpo16DIP, UI13, titolo17semibold, etichette12 | Gerarchia leggibile, azioni compatte |
| Vetro già opzionale nella cornice | Colori grafite dedicati, bordo neutro e angoli DWM, contenuto opaco | Materiale leggero senza ridurre contrasto del testo |
| Posizione ancorata in alto a destra | Trascinamento del titolo e memoria per monitor in DIP | L'utente dispone il testo dove serve |
| Ridimensionamento sempre ancorato | Dimensione/posizione manuali coerenti anche con dashboard visibile | Refresh non annulla lo spostamento o restringe il pannello |
| Errori di posizione non riconoscibili | Non salvato e retry esplicito, reset con rollback se non entra | Conservare la posizione senza perdita silenziosa |

Le indicazioni Unslop di [Damir Sokolovsky](https://github.com/heydamir/unslop)
(CC BY4.0, adattamento locale APTIOS) e la skill Emil Design Engineering
sono state usate come guida. Non viene distribuito codice di queste skill
nel processo dell'app.

## Come usarlo

Trascina la scritta **Assistente call** nella barra superiore. Il pannello
si muove all'interno del monitor Assistant assegnato e della sua area utile,
lasciando la fascia della notch. Il trascinamento non ferma ASR/AI e non
riapplica impostazioni generali. Titolo e spazi liberi della barra sono la
presa; pulsanti, bordi di resize ed editor conservano le proprie azioni.

La posizione viene salvata a fine gesto in `call-panel-position.json`,
separatamente dalle dimensioni e da settings.txt. Si memorizzano monitor e
offset DIP, non coordinate globali. Coordinate negative dei monitor e DPI
120/144/192 sono coperte dai controlli puri. Un monitor diverso non eredita
per caso la vecchia posizione. Per cambiare schermo usa **Settings >
Assistant monitor**: la transizione mantiene il comportamento di arresto
e nuova conferma. Non è stato aggiunto trascinamento libero fra monitor.

Doppio clic sul titolo ripristina l'ancoraggio. Se i due pannelli non
entrano nello spazio disponibile, un avviso conserva la posizione manuale
invece di perderla. **Non salvato** indica un errore di persistenza; il
pulsante ritenta senza ricaricare il provider. La posizione manuale può
sovrapporsi alla dashboard per scelta dell'utente. Non vengono aggiunti
worker, timer, texture animate o dipendenze.

## Materiale e privacy

Il vetro nativo resta limitato alla cornice su Windows11 compatibile con
trasparenza attiva, DWM, contrasto elevato disattivato e risparmio energetico
spento. Altrimenti torna la superficie opaca e gli attributi DWM di sistema.
Non si applica trasparenza alla finestra intera: editor e testo restano
opachi. Il contrasto dei token sulle superfici effettive ha un controlloAA.

L'assistente è ancora una finestra di primo livello del nostro processo,
senza owner Teams o altro programma. L'affinità WDA_EXCLUDEFROMCAPTURE viene
applicata prima di mostrarla e non viene rimossa dal movimento: stessoHWND,
nessuna nuova finestra di trascrizione. Un errore mantiene il comportamento
failclosed già presente. Nel profilo usato Graphite ed Exclude from capture
erano già attivi; non sono stati sovrascritti.

L'accettazione dell'API non prova la cattura di Teams/Discord o di un altro
client. Verifica l'anteprima nella modalità reale di condivisione della
singola finestra: non viene promessa esclusione universale da ogni sistema.
[Comportamento e limiti](../../SCREEN-PRIVACY.md).

## Verifiche

- **233 test** e release GNU riusciti su fonti congelate, dopo le correzioni
  individuate nella revisione indipendente: errore posizione visibile,
  dimensione manuale coerente con dashboard, reset con rollback.
- Test di parsing/limiti/overflow/DPI, clamping pixel senza quantizzazione,
  area trascinabile che non prende input, fit manuale e contrasto testo.
- [Revisione indipendente e impronte](REVIEW.md).
- `--privacy-check` eseguito: Windowsbuild26300 e DWM attivo supportano la
  richiesta; nessuna finestra creata, affinità applicata a finestra reale o
  condivisione provata. [Metadati](PRIVACY-METADATA.json).
- Graphify AST aggiornato localmente:53sorgenti, nessun backendLLM/rete.

Non sono stati verificati resa visiva, drag reale, DPI nativo, condivisione,
font concretamente selezionato da GDI o risorse RAM/CPU di questo layout.
Nessun nuovo audio, ASR o richiesta AI è stato eseguito. La prova di uscita
Realtek0.1.18 è storica e non viene attribuita a questa build.

Su questo PC la copia chiusa è stata aggiornata18→19 con backup e impronte
verificate. ProfiloWhisper, impostazioni e file layout esistenti non sono
cambiati. La GUI non è stata avviata. [Build e impronte](VALIDATION.json).
