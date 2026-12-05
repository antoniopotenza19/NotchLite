// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! Presentation only: an unfamiliar or ambiguous response is always shown whole.

/// Recognize only the exact, two-section contract requested by our AI worker.
/// Return a borrowed suffix: the original string remains available for copying.
pub(super) fn suggested_answer(raw: &str) -> Option<&str> {
    const HEADERS: [&str; 4] = ["Domanda riletta:", "Risposta suggerita:", "Question reviewed:", "Suggested answer:"];
    for (question, marker) in [(HEADERS[0], "\nRisposta suggerita:"), (HEADERS[2], "\nSuggested answer:")] {
        let Some(body) = raw.strip_prefix(question) else { continue; };
        let (reviewed, suggested) = body.split_once(marker)?;
        if reviewed.trim().is_empty() || suggested.trim().is_empty() { return None; }
        // Repeated/mixed headers may be quoted source text or a new format.
        // Never hide any part of such output behind our presentation toggle.
        if HEADERS.iter().any(|header| reviewed.contains(header) || suggested.contains(header)) { return None; }
        return Some(suggested.trim_start_matches([' ', '\t', '\r', '\n']));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_sections_show_answer_first_without_altering_raw_copy_text() {
        for raw in ["Domanda riletta: Che cos’è std::move?\nRisposta suggerita: È un cast.\n", "Question reviewed:\r\nWhat is noexcept?\r\nSuggested answer:\r\nAn exception specification.\n"] {
            let answer = suggested_answer(raw).unwrap();
            assert!(raw.ends_with(answer));
            assert!(!answer.contains("reviewed:") && !answer.contains("riletta:"));
        }
    }
    #[test]
    fn unknown_errors_instructions_and_ambiguous_envelopes_remain_whole() {
        for raw in ["Network error: retry later", "Answer: useful text", "Question reviewed: q\nSuggested answer:", "Question reviewed:\nSuggested answer: a", "Question reviewed: q\nSuggested answer: a\nSuggested answer: b", "Question reviewed: q\nRisposta suggerita: a", "prefix\nQuestion reviewed: q\nSuggested answer: a", "Domanda riletta: q\nRisposta suggerita: quoted Question reviewed: text"] {
            assert_eq!(suggested_answer(raw), None, "{raw}");
        }
    }
}
