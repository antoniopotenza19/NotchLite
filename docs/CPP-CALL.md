# Preparare una call tecnica C++ in inglese

Per acquisire ciò che senti, puoi scegliere **Uscita audio · nome** in Controlli: include tutte le app su quel dispositivo, senza microfono. [Uso e prova dei livelli](loops/output19/STATUS.md).

La preview 0.1.18 conserva lingua e risposta su comando della 0.1.16 e aggiunge una scelta Teams più ampia, esplicita, con diagnosi dei livelli. Il modello ASR installato e il provider AI non vengono sostituiti da questo flusso.

1. Abilita **Settings > Call assistant** e apri **Controlli**.
2. Scegli l'app della chiamata. Il menu elenca le app con una sessione audio disponibile; il rilevamento non avvia l'ascolto. Teams e Discord usano lo stesso percorso process-loopback: la comparsa del pannello da sola non prova che arrivino campioni audio.
3. Nel menu accanto alla sorgente scegli **EN · English** per la nuova sessione.
4. Se utile, importa un TXT/Markdown UTF-8 tramite **Importa**, poi controlla l'anteprima. Massimo 2048 byte. `docs/cpp/CPP-CALL-CONTEXT.txt` contiene un promemoria C++ in inglese senza dati personali.
5. Premi **Trascrivi + AI**. Questo conferma l'acquisizione e abilita il permesso AI; non avvia ancora worker AI, server o invii. **Trascrivi** da solo lascia l'AI disattivata.
6. Lascia finire la domanda, poi premi **Rispondi** o **Ctrl+Caps Lock**. Il controller raccoglie i campioni già consegnati ad `AudioMonitor`, sigilla la porzione e attende che tutti i suoi segmenti ASR siano completati prima di inviarla all'AI. Il confine non è una misura dell'istante hardware del tasto.
7. Leggi **Question reviewed:** e **Suggested answer:**. L'AI deve correggere prudentemente soltanto errori evidenti; può proporre un chiarimento se il testo è ambiguo. L'originale resta nella trascrizione. Le frasi nuove continuano ad accumularsi per il prossimo invio anche durante la generazione.
8. Un secondo invio durante il lavoro viene ignorato. Se compare un errore, premi di nuovo **Rispondi** per riprovare la stessa domanda sigillata. **Stop** annulla audio e richieste; per cambiare lingua o sorgente conferma una nuova sessione dopo Stop. Chiudere il pannello interrompe il lavoro.

Prima della call tecnica verifica l'arrivo del testo con **Trascrivi**. Se Teams è udibile ma la sorgente esatta è silenziosa, premi **Stop** e scegli **Microsoft Teams · intera app**, quando disponibile, poi conferma di nuovo **Trascrivi**. È il sottoalbero di un antenato Teams verificato e dei figli; può contenere altri suoni prodotti da quei processi. L'opzione non compare se la catena non è verificabile e non viene mai scelta automaticamente. Due voci con lo stesso PID e lo stesso ambito non cambiano filtro. Quando la trascrizione arriva, Stop e nuova conferma **Trascrivi + AI** abilitano le risposte su comando. [Diagnosi e contatori](TEAMS-DIAGNOSTICS.md).

La scorciatoia è registrata solo con sessione AI confermata e pannello visibile; funziona anche mentre usi l'app della call. Un conflitto lascia disponibile **Rispondi** e produce un avviso. Nascondere o minimizzare il pannello, oppure Stop, ritira la scorciatoia. Durante attesa ASR o risposta AI, pulsante e tasto non inviano una seconda domanda.

| Scelta | Trascrizione | Risposta su comando |
| --- | --- | --- |
| Profilo | Lingua del profilo locale esistente | Lingua ricavata da quel profilo |
| IT · Italiano | Italiano | Italiano |
| EN · English | Inglese | Inglese |
| Auto | Rilevamento del motore locale | Lingua della domanda |

Per una conversazione sicuramente in inglese usa **EN · English**. Frasi brevi o miste e termini di programmazione possono rendere ambiguo il rilevamento automatico. La scelta resta in memoria tra Stop e una nuova call; al riavvio riparte da **Profilo**. Non riscrive il runtime né cambia il modello installato. Il contesto importato aiuta a interpretare il testo dopo l'invio esplicito; non è un dizionario acustico di Whisper. Il codice nelle risposte non viene eseguito. **Riassumi** resta in italiano; **Trad.IT / Trad.EN** sono azioni separate.

L'acquisizione riguarda l'uscita dell'app scelta e dei suoi processi figli, senza microfono né fallback all'audio di tutto il sistema. Non separa le persone: se l'app riproduce il tuo audio o riceve un'eco remota, questi possono essere trascritti. Un browser può comprendere anche altre schede.

Il buffer domanda è limitato a 16 KiB UTF-8 o 256 unità ASR. In caso di overflow, Stop e nuova sessione evitano l'invio di una domanda incompleta. L'attesa del completamento ASR scade dopo 45 secondi; il lavoro AI ha limite 85 secondi. Sono limiti operativi, non una promessa di risposta entro due secondi. Il servizio può consumare più campioni per elaborare una domanda lunga.

Il backend usa il server Codex locale condiviso con accesso ChatGPT già configurato. Serve una versione compatibile e quota disponibile; non si collega alle chat del server incorporato di Desktop. Modello effettivo, richieste e metriche disponibili compaiono in Controlli. Vedi [collegamento](CODEX-SHARED-SERVER.md), [percorso AI](CALL-LIVE.md), [diagnosi Teams](TEAMS-DIAGNOSTICS.md).

Lo stato e i limiti della 0.1.17 sono in [teams18/STATUS.md](loops/teams18/STATUS.md). Le verifiche della 0.1.16 restano storiche in [manual17/STATUS.md](loops/manual17/STATUS.md). Il confronto ASR precedente resta in [cpp16/STATUS.md](loops/cpp16/STATUS.md). Test e replay sintetici non certificano una call reale Teams/Discord o il funzionamento della scorciatoia sul desktop.
