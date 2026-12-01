# Revisione indipendente — PCM debole prima della trascrizione

Il revisore `audio_review23` ha letto `prepare_quiet_pcm`, il chiamante
`CallSession::push_audio`, Segmenter, coda STT e confini della revisione
manuale. Nessuna modifica al prodotto, esecuzione Cargo, apertura GUI,
acquisizione audio, esecuzione STT o richiesta AI da parte del revisore.
Metodo: Ponytail Review del progetto. Perimetro limitato a questo fix.

## Che cosa cambia

Un chunk PCM posseduto dalla trascrizione viene amplificato prima della
soglia RMS e dell'invio ASR. Il massimo guadagno intero è 32 e il target
massimo è 6000/32768. Il picco zero e gli ingressi già forti restano invariati;
la routine non attenua. Non cambia l'uscita audio di Windows.

## Risultato

**Nessun difetto concreto aperto nel perimetro letto**, subordinatamente al
gate del coordinatore sui sorgenti congelati. I controlli letti:

- Il picco è calcolato dopo conversione a i32: anche i16::MIN è gestito
  senza overflow. Se il picco è almeno 6000 non cambia nulla. Negli altri casi
  il guadagno è `min(32,6000/peak)`; il prodotto non supera 6000 in modulo.
  Moltiplicazione saturante e clamp difendono ulteriormente il cast a i16.
- Il numero e l'ordine dei campioni restano uguali. La routine riusa lo
  stesso buffer, senza nuova coda, thread, allocazione o cache persistente.
  Sono due passate lineari su un chunk già limitato dal chiamante.
- `push_audio` respinge sessioni fermate, generazioni vecchie, rate o
  dimensioni inattese prima del guadagno. La sorgente confermata e il
  microfono restano responsabilità del livello capture, non vengono aperti
  o modificati da questo helper.
- La salute capture viene misurata a monte sui campioni originali. Il
  guadagno prepara solo la copia posseduta da STT: i valori PCM di diagnosi
  non diventano falsamente più alti.
- L'overlap già conservato da Segmenter non attraversa di nuovo l'helper.
  Sigillatura della domanda, numerazione/coda, attesa degli esiti e Stop
  mantengono i controlli precedenti. Il guadagno non invia richieste AI.

Le cinque regressioni lette usano il codice di produzione: voce sintetica
picco 40 che attraversa la soglia e conserva la stessa allocazione;
zero/rumore di 1 bit sotto soglia; impulso sparso non promosso a segmento;
scansione dei picchi 1..6000 ed estremi PCM; sigillo manuale e overlap senza
ripetizione di vecchio parlato. Test/build effettivamente eseguiti sono
responsabilità del coordinatore, registrati nel gate della preview 0.1.24.

## Evidenza limitata fornita al revisore

Il record privato `public-fixture-comparison.json` è stato letto, non
rieseguito. Descrive un solo campione pubblico FLEURS italiano di 6 secondi:

| Variante | Picco | Testo riportato | Tempo interno riportato |
| --- | ---: | --- | ---: |
| Originale | 10618 | Frase di riferimento esatta | 3358 ms |
| Ridotto | 40 | «Grazie.» | 4775 ms |
| Ridotto e preparato, guadagno 32 | 1280 | Frase di riferimento esatta | 2158 ms |

Il controllo CLI di file non è una call e non attraversa da solo il percorso
live capture→Segmenter. La corrispondenza tra preparazione del file e chunk
100 ms deve essere conservata nel record di equivalenza del coordinatore.
Questi sono singoli tentativi sul medesimo campione, non distribuzioni di
latenza, prova di miglioramento generale o confronto di modelli. Non
supportano una promessa di velocità, accuratezza nelle call reali, parlato
misto, termini C++ o distinzione dei parlanti.

Il riscontro dei livelli reali fornito dal coordinatore (picco 39) spiega
perché la vecchia soglia RMS 180 non poteva attivarsi: un RMS non supera
il massimo assoluto dei campioni. Non prova, da solo, che il suono fosse
voce o che il guadagno risolva ogni errore ASR.

## Limiti da conservare

Questo helper non è un denoiser o un rilevatore di voce: amplifica anche
rumori di fondo non nulli, che possono superare la soglia. La VAD a valle
resta responsabile del filtro non-speech. Zero e rumore 1 bit hanno i controlli
letti, non viene dichiarata assenza universale di falsi positivi. Il guadagno
viene deciso per chunk e non implementa smoothing/attack/release; il suo
comportamento su livello variabile o rumore deve essere osservato sul campo.

Nessun nuovo benchmark RAM/CPU e nessuna nuova registrazione della call
sono attribuiti a questa review. Restano da verificare riconoscimento su
altre voci, rumore, alternanza IT/EN, ascolto reale e ordine degli eventi
nativi. Eventuali discontinuità restano gestite dal livello capture.

## Fonte congelata letta

```text
src/call_session.rs  07d8f4da9ca5b5ea3bf1dd40f04332d984152380fcbf618c2764eb7786a0a216
```

Verdetto: fix locale e limitato, idoneo a preview sperimentale dopo il gate.
La prova singola pubblica non viene estesa alla qualità complessiva dell'ASR.
