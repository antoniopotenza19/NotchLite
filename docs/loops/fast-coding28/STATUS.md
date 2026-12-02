# Risposte coding rapide — 0.1.30

Il catalogo effettivo del collegamento Codex pubblicizza GPT-6.2 Sol con sforzo minimo low e tier priority, etichettato Fast. Non pubblicizza Ultrafast. La call preferisce ora questa configurazione; in assenza del nuovo modello usa GPT-6.1 Sol compatibile, preferendo un tier Fast disponibile a uno Standard. Se nessun modello Sol pubblicizza Fast, richiede esplicitamente default.

La selezione usa model/list senza cambiare configurazioni globali, login o piano. Modello, tier e sforzo sono verificati nella risposta di thread/start prima di avviare il turno tecnico e inviare testo della call. Un modello/tier non confermato interrompe il task con causa visibile. I campioni ereditano il tier persistente del seed; il loro envelope sicuro e le policy di approvazione rimangono invariati.

Fast può usare più quota dell’abbonamento. La documentazione distingue [Fast e Ultrafast](https://learn.chatgpt.com/docs/agent-configuration/speed); questa versione richiede soltanto il tier pubblicizzato dal catalogo effettivo. Il tier confermato dimostra la configurazione richiesta al server, non una cattura del traffico finale del provider o un’accelerazione garantita.

## Misure e correttezza

Stessa domanda sintetica breve unique_ptr/shared_ptr, a breve distanza: configurazione precedente gpt-6.1-sol 8,783 secondi; candidata gpt-6.2-sol priority 6,492 secondi. Una misura per configurazione, incluse preparazione e attesa: non è un benchmark statistico.

Due risposte al batch C++ sono arrivate in 8,729 e 9,651 secondi, entrambe con due richieste inclusa la preparazione. I tre argomenti sono std::move/stringa spostata, invalidazione vector e cicli shared_ptr/weak_ptr. La prima risposta è stata valutata da un revisore separato con rubrica semantica 9/9 e nessuna affermazione vietata; la seconda conserva le stesse distinzioni. [Prove sintetiche](BENCHMARKS.json), [rubrica](CORRECTNESS.md).

Le prove hanno usato testi fissi tramite il vero worker ReviewReply, senza microfono, audio della call, desktop o normale GUI. Non includono il tempo ASR di una call reale. La risposta continua a mostrare domanda riletta e suggerimento; il batch ripete le tre domande prima della risposta, quindi la lettura può richiedere scroll. Queste fixture non certificano la correttezza di tutte le risposte di coding.

277 test superati e build release locked/offline sullo stesso sorgente congelato. Regressioni su catalogo, tier pubblicizzato, sforzo low, conferma esatta e diagnostico a input fisso. [Gate](VALIDATION.json), [revisione](REVIEW.md).

La copia installata chiusa è stata aggiornata alla 0.1.30 con backup e hash verificati. Impostazioni, layout e runtime Whisper conservano le impronte precedenti. Nessuna GUI normale riavviata. [Registro](INSTALLED.json).
