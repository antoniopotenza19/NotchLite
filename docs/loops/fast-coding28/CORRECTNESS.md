# Rubrica C++ e revisione delle risposte

Tre casi, valutati semanticamente; non è richiesta una formulazione identica.

1. std::move è un cast, non trasferisce da solo risorse. Nel caso della stringa non const il costruttore move lascia la sorgente valida ma in stato non specificato. Non è lecito affermare che sia sempre vuota o sempre inutilizzabile. [Helpers](https://eel.is/c++draft/forward), [moved-from library types](https://eel.is/c++draft/lib.types.movedfrom).
2. push_back senza riallocazione conserva begin e riferimento al primo elemento, ma invalida il vecchio end. Quando size uguaglia capacity prima dell’inserimento, la riallocazione invalida tutti e tre. [Vector modifiers](https://eel.is/c++draft/vector.modifiers).
3. I proprietari forti di un ciclo shared_ptr possono mantenersi reciprocamente in vita; un arco weak_ptr non possiede l’oggetto. lock restituisce un shared_ptr da verificare prima dell’uso. [Shared ownership](https://eel.is/c++draft/util.smartptr.shared.general), [weak_ptr observers](https://eel.is/c++draft/util.smartptr.weak.obs).

Revisore distinto dall’autore, sui file sintetici effettivi: 3/3 per ciascun caso nella prima risposta e nessuna asserzione falsa nella risposta breve unique_ptr/shared_ptr. La seconda risposta del batch, verificata dal coordinatore, conserva le stesse condizioni. Le omissioni non richieste di overhead o esempi aggiuntivi non sono state considerate errori. Nessun programma generato è stato compilato: le domande riguardano regole della libreria standard.
