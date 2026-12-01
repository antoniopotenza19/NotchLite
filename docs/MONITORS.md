# Monitor della notch e pannelli call

In **Settings > Notch monitor** scegli lo schermo della notch principale.
Ogni clic passa al monitor successivo, incluso quello primario. Il valore
DISPLAY1, DISPLAY2 ecc. identifica il dispositivo Windows; la scelta viene
salvata e applicata subito, senza usare un launcher con spostamenti fissi.
Un profilo senza preferenza usa il primario. Se lo schermo scelto viene
scollegato, la notch torna temporaneamente al primario conservando la scelta
per il successivo ricollegamento.

La notch si allinea in alto al centro dell'area utilizzabile dello schermo,
rispettando anche una barra delle applicazioni superiore. Il pannello mantiene
la propria scala grafica corrente: questo incremento non certifica la gestione
completa di cambi DPI diversi fra monitor. Se l'area scelta non contiene la
finestra, la notch usa temporaneamente il primario, conservando la preferenza;
non si avvia in una posizione tagliata.

**Assistant monitor** sceglie separatamente il monitor secondario dei pannelli
chat e call. Quando la notch si trova sullo stesso monitor, i pannelli lasciano
libera la fascia superiore che contiene l'intera notch aperta, più un margine.
In questo modo il testo non finisce dietro la notch e il pannello non salta
quando la capsula si apre o si chiude. Su schermi piccoli possono restare
indisponibili, invece di sovrapporre i controlli o spostarsi sul primario.

Dalla 0.1.20 puoi trascinare il titolo Assistente call anche sul primario:
la scelta manuale viene ricordata e conserva la trascrizione. La dashboard
resta sul secondario. Il doppio clic sul titolo ripristina l’ancoraggio.
Il monitor ricordato deve esistere e contenere il pannello; nessun ripiego
automatico sostituisce la tua scelta. Ricaricare le impostazioni o cambiare
realmente la configurazione degli schermi interrompe l’ascolto; per riprenderlo
serve una nuova conferma. Le impostazioni tray e
cattura sono descritte in [SCREEN-PRIVACY.md](SCREEN-PRIVACY.md).

La 0.1.21 conserva uno snapshot del gesto: **Esc** ripristina dimensioni desiderate e rettangolo della dashboard collegata, oltre alla posizione call. Una revoca di topologia elimina lo snapshot: un evento tardivo di fine gesto non riapplica la disposizione precedente. Eventi/DPI nativi restano da collaudare: [registro corrente](loops/polish22/STATUS.md).
