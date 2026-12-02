# Revisione del collegamento rapido

Revisione separata dall’implementazione, con sorgenti, chiamanti e schema generato dal CLI fissato. Il percorso sample effettua il fork delle opzioni del padre e ripristina le impostazioni; modifica soltanto lo sforzo. Il tier del seed è quindi ereditato. Il filtro finale modello/provider resta un confine distinto dalla configurazione confermata.

Un rilievo corretto: il fallback Standard inviava null, che il server poteva ereditare o normalizzare. Ora richiede default esplicito e accetta soltanto la conferma default. Il test copre anche il rifiuto della conferma null.

Nessun ulteriore difetto concreto individuato nel perimetro: preferenza Fast, modello e low verificati prima del testo, input diagnostici fissi, provider OpenAI e policy in sola lettura conservati. Nessuna modifica di credenziali, config globale, approvazioni o envelope sample. Il revisore non ha eseguito audio, AI o desktop; i risultati generati e i log sono stati letti separatamente.
