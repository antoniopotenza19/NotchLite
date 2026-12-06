# Pannello grafite coerente, 0.1.36

6 dicembre 2026. Branch `agent/premium-controls36`, sopra `agent/frameless-shell35`. Il pannello call conserva il guscio senza stili di cornice e ridisegna Controlli per condividere la gerarchia del lettore. [Direzione](DIRECTION.md), [dati di verifica](EVIDENCE.json), [correzioni riutilizzabili](MEMORY.json).

## Cosa cambia

La sorgente non ha più un contenitore rialzato. Sorgente, lingua, avviso e campi condividono margini di 24 DIP. I valori usano il carattere di sistema regolare a 16 DIP, le etichette restano almeno 13 DIP e l'avviso 14 DIP. I campi hanno superfici piene morbide senza contorni normali annidati; focus, selezione nativa e popup restano disponibili. Il footer riserva l'accento alla conferma principale; Importa, Dettagli, Ignora e Stop sono più leggeri. Il titolo della domanda riletta diventa metadato subordinato, con lo stesso target nativo.

Il lettore conserva 560×360 DIP e minimo 300×320; Controlli minimo 520×440. Risposta e trascrizione mantengono caratteri e dati completi. Nessun nuovo framework, worker, timer di animazione, provider o motore ASR. Il font aggiunto segue il ciclo delle risorse native esistente. Contrasto elevato conserva il proprio trattamento.

| Prima, 0.1.35 | Dopo, 0.1.36 |
| --- | --- |
| ![Controlli precedenti](../../design/premium36/before-controls.png) | ![Controlli attuali](../../design/premium36/controls.png) |

![Lettore attuale](../../design/premium36/reader.png)

## Verifica

312 test Rust e release locked/offline su input congelati. Diciassette fixture native di finestre proprie mai mostrate, comprendenti contesto compilato, ascolto, attesa, errore, testo espanso e misura minima.

Un verificatore indipendente ha scelto prima dell'implementazione il caso 520×440 durante ascolto/lavoro, con seconda sorgente B fra due nomi lunghi con prefisso identico, dettagli aperti e Stop a fuoco. Il percorso usa i comandi veri di apertura/chiusura Controlli da un lettore preferito 300×320. Verifica sorgente invariata, identità completa e scope disponibili, campi bloccati, solo Stop nel footer attivo, assenza di sovrapposizioni e preferenza/testo/selezione conservati. Il focus è dipinto sinteticamente con il painter di produzione.

Le altezze dei combo e i font sono osservati sui child HWND reali con GetClientRect, CB_GETITEMHEIGHT e WM_GETFONT/metriche GDI. Il solo rettangolo progettato non viene usato come prova della dimensione nativa. Restano attive le regressioni della shell 0.1.35 su stili senza cornice, annullamento, ripristino del peer e commit al rilascio; le anteprime mantengono RGBA dalla regione Win32 reale.

Nessun normale avvio, desktop, microfono, audio, servizio AI o clipboard usato per queste verifiche. La resa del compositore e mouse, tastiera, lettori di schermo e transizioni DPI fisici restano separati. Nessun nuovo benchmark RAM o confronto di accuratezza/velocità ASR è dichiarato.

## Consegna

Il pacchetto contiene eseguibile, guida, confronto HTML offline e licenze. L'eseguibile usa il profilo AppData già esistente; il pacchetto non è un profilo isolato e non contiene modelli, runtime GPU, account, impostazioni personali o registrazioni. La sua impronta è confrontata con il binario verificato e la copia installata. La distribuzione resta una preview.

## Riferimenti e prosecuzione

Le decisioni di gerarchia e separazione delle superfici sono coerenti con [Panels](https://developer.apple.com/design/human-interface-guidelines/panels), [Layout](https://developer.apple.com/design/human-interface-guidelines/layout) e [Materials](https://developer.apple.com/design/human-interface-guidelines/materials) di Apple, adattate al pannello Win32 opaco del progetto. Non è un'implementazione di Liquid Glass.

Sono stati studiati separatamente [Plip](https://github.com/hussainn7/plip-oss), [Atticus Mac](https://github.com/SaarthurR/atticus-mac) e [Yogurt](https://github.com/FrigadeHQ/yogurt) per possibili stati ridotti del pannello e un confronto ASR futuro. Nessun loro codice o modello è incluso in questa release. Le proposte e le osservazioni dei salvati appartengono al registro privato dell'utente.

Misure native a 96 DPI: due combo chiusi alti 40 px, righe selezionate 34 px e glifi 21 px; i quattro campi installano davvero il font logico 16 DIP. Contesto 44 px e termini 24 px.

Copia installata aggiornata ad app chiusa con backup 0.1.35; impostazioni e manifest Whisper invariati. Binario 2,782,720 byte, SHA-256 `2bbf09f2bd7c15a6206c9bc6dcd641ecd685e56fb68cfba30a08a214f3f516fc`. ZIP 2,099,319 byte, SHA-256 `8a0c3fed4480a8a847d0d4e9c8f9f0c8533c9107eee2a21b0bf11e19f5a6860d`. L'app normale non è stata avviata.
