# Invio con Ctrl+Caps Lock o pulsante Rispondi

Aggiornamento della preview 0.1.16 dopo il freeze `c2b5280`.
La combinazione corrente è **Ctrl+Caps Lock** (Bloc Maiusc), che sostituisce
Ctrl+Alt+Spazio. In alternativa si fa un normale clic sul pulsante **Rispondi**
nella vista Lettura. Entrambi invocano la stessa RequestCallReview; non si
intercettano clic generici del mouse. La trascrizione continua per la domanda
seguente; Stop ferma ascolto e AI. Il microfono rimane escluso.

La registrazione resta Win32 RegisterHotKey, MOD_CONTROL | MOD_NOREPEAT e
VK_CAPITAL, senza hook o nuove dipendenze. Stesse condizioni: sessione AI
confermata e pannello visibile; busy ignora altri invii, Stop revoca tutto,
collisione di tasti rende disponibile il pulsante. Il solo Caps Lock non
invia una domanda. Non viene aggiunta una rimappatura dello stato maiuscole
Windows.

Verifica del coordinatore: letti registrazione, filtro esatto WM_HOTKEY,
percorso BN_CLICKED e messaggi di stato. Il test esistente ora controlla
Ctrl+Caps Lock e rifiuta Caps Lock da solo, la vecchia combinazione, ID o
modificatori sbagliati. **212 test passati e release GNU compilata** su
sorgenti fermi. Graphify AST aggiornato. [Impronte](HOTKEY-VALIDATION.json).

Nessuna interazione desktop, registrazione nativa della hotkey, clic reale,
nuovo ascolto o richiesta AI eseguiti. Il replay e la revisione indipendente
precedenti restano prove del loro freeze; questa piccola modifica ha un
autocontrollo dichiarato, senza attribuire al revisore una nuova lettura.
