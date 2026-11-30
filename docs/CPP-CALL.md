# Preparare una call tecnica C++ in inglese

Questa scelta della lingua è disponibile nel branch `agent/cpp-call-ready`.
La preview precedente 0.1.14 non contiene il nuovo selettore.

1. Abilita **Settings > Call assistant** e apri **Controlli**.
2. Scegli la sorgente della chiamata nel menu a sinistra. Il menu può elencare
   soltanto le app con una sessione audio disponibile; il rilevamento non
   avvia l'ascolto.
3. Nel menu accanto alla sorgente scegli **EN · English**. La scelta riguarda
   la trascrizione e la lingua dei suggerimenti AI live della nuova sessione.
4. Se utile, importa un breve TXT/Markdown UTF-8 con il contesto tecnico
   tramite **Importa**, poi controlla l'anteprima. Massimo 2048 byte.
5. Premi **Trascrivi + AI** per ricevere testo e suggerimenti automatici.
   **Trascrivi** da solo lascia spenti i suggerimenti. La conferma riporta
   alla lettura; **Controlli** permette di vedere profilo, stato ed errori.
6. **Stop** revoca audio e richieste. Per cambiare lingua premi prima Stop e
   conferma una nuova sessione. Chiudere il pannello interrompe il lavoro.

Il selettore ha quattro scelte:

| Scelta | Trascrizione | Suggerimenti live |
| --- | --- | --- |
| Profilo | Lingua del profilo locale esistente | Lingua ricavata da quel profilo |
| IT · Italiano | Italiano | Italiano |
| EN · English | Inglese | Inglese |
| Auto | Rilevamento del motore locale | Lingua della domanda |

Per una conversazione sicuramente in inglese usa **EN · English**. Frasi
brevi o miste, soprattutto con simboli e termini di programmazione, possono
rendere ambiguo il rilevamento automatico. La scelta resta in memoria tra
Stop e una nuova call; al riavvio dell'app riparte da **Profilo**. Non viene
riscritto il file del runtime, né cambiato il modello installato.

Il contesto importato viene inviato solo dopo l'azione AI esplicita. Aiuta
il suggerimento testuale a interpretare la domanda; non viene usato come
prompt acustico o dizionario di Whisper. Il codice citato nelle risposte è
soltanto testo: non viene eseguito.

Il backend usa il server Codex locale condiviso già configurato con accesso
ChatGPT. Serve una versione compatibile e quota disponibile; non si collega
alle chat attive del server incorporato di Desktop. Preparazione e generazione
richiedono tempo: la cadenza dello scheduler non garantisce una risposta
completa entro due secondi. Vedi [collegamento](CODEX-SHARED-SERVER.md) e
[confini del ponte](CALL-LIVE.md).

Il selettore e i controlli della sorgente sono nativi Win32, sulla stessa riga
per conservare spazio al testo. I test puri controllano opzioni ammesse,
notifiche nascoste o tardive, stato busy e geometrie minime/DPI. Nessuna prova
sul desktop, dialogo, microfono o call reale è stata eseguita da questo ramo.

Il file pronto `docs/cpp/CPP-CALL-CONTEXT.txt` contiene un promemoria C++
in inglese da importare. Non contiene dati personali. Riepilogo e traduzioni
sono azioni separate: il riepilogo resta in italiano e le traduzioni seguono
il pulsante IT/EN.
