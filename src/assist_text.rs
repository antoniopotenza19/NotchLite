// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! Native EDIT payload and selection policy, without windows or clipboard I/O.

/// Hard line breaks in native EDIT controls are CRLF. Return the exact UTF-16
/// payload used by WM_SETTEXT, including its terminating NUL.
pub fn payload(value: &str) -> Vec<u16> {
    let mut result = Vec::with_capacity(value.len() + 1);
    let mut previous_cr = false;
    for mut ch in value.chars() {
        if ch == '\0' { ch = '\u{FFFD}'; }
        if ch == '\n' && !previous_cr { result.push(13); }
        result.extend_from_slice(ch.encode_utf16(&mut [0; 2]));
        previous_cr = ch == '\r';
    }
    result.push(0);
    result
}

/// RichEdit indexes paragraphs using one CR, including when input used CRLF.
/// Keep this representation for both the payload and native selection checks.
pub fn rich_payload(value: &str) -> Vec<u16> {
    let mut result=Vec::with_capacity(value.len()+1);
    let mut previous_cr=false;
    for mut ch in value.chars() {
        if ch=='\0' {ch='\u{FFFD}';}
        if ch=='\n' {
            if !previous_cr {result.push(13);}
        }else {result.extend_from_slice(ch.encode_utf16(&mut [0;2]));}
        previous_cr=ch=='\r';
    }
    result.push(0);result
}

/// Both slices exclude their terminating NUL; selection positions are native
/// UTF-16 units. Keep a selection only when its entire preceding text is stable.
/// Replaced or trimmed history must not silently select unrelated words.
pub fn retains_selection(old: &[u16], next: &[u16], start: u32, end: u32) -> bool {
    if start == end { return false; }
    let (start, end) = (start.min(end) as usize, start.max(end) as usize);
    let boundary = |text: &[u16], pos: usize| {
        pos <= text.len() && (pos == 0 || pos == text.len()
            || !(matches!(text[pos - 1], 0xD800..=0xDBFF) && matches!(text[pos], 0xDC00..=0xDFFF)))
    };
    boundary(old, start) && boundary(old, end) && boundary(next, start) && boundary(next, end)
        && old.get(..end) == next.get(..end)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn units(value: &str) -> Vec<u16> { let mut value = payload(value); value.pop(); value }

    #[test]
    fn native_payload_has_consistent_line_breaks_and_no_embedded_terminator() {
        assert_eq!(payload("a\nb\r\nc\0🚀"), "a\r\nb\r\nc\u{FFFD}🚀\0".encode_utf16().collect::<Vec<_>>());
        assert_eq!(payload(""), vec![0]);
    }

    #[test]
    fn rich_payload_uses_native_cr_positions_and_preserves_surrogates() {
        let value=rich_payload("a\r\nb\nc\rd\0🚀\n");
        assert_eq!(value,"a\rb\rc\rd\u{FFFD}🚀\r\0".encode_utf16().collect::<Vec<_>>());
        let old=rich_payload("Q\r\nC++ 🚀");let next=rich_payload("Q\nC++ 🚀\nnext");
        assert!(retains_selection(&old[..old.len()-1],&next[..next.len()-1],6,8));
        assert!(!retains_selection(&old[..old.len()-1],&next[..next.len()-1],7,8));
    }

    #[test]
    fn appended_live_words_keep_selected_utf16_text_including_emoji_and_lines() {
        let old = units("Question\r\nC++ 🚀");
        let next = units("Question\nC++ 🚀\nnext words");
        assert!(retains_selection(&old, &next, 14, 16));
        assert!(!retains_selection(&old, &next, 15, 16), "Never restore half a surrogate pair");
        assert!(!retains_selection(&old, &next, 16, 16), "A caret is not a selection");
        let mut later_changed = units("Question\nC++ 🚀\nrevised answer");
        later_changed.extend(units(" more"));
        assert!(retains_selection(&old, &later_changed, 0, 8));
    }

    #[test]
    fn replaced_or_trimmed_history_does_not_restore_stale_selection() {
        let old = units("alpha beta");
        assert!(!retains_selection(&old, &units("alpha gamma"), 6, 10));
        assert!(!retains_selection(&old, &units("beta new words"), 6, 10));
        assert!(!retains_selection(&old, &units("alpha"), 6, 10));
        assert!(!retains_selection(&old, &old, 0, u32::MAX));
    }

    #[test]
    fn selection_positions_above_packed_16_bit_limit_remain_full_width() {
        let old = units(&"🚀".repeat(40_000));
        let mut next = old.clone(); next.extend(units(" next"));
        assert!(retains_selection(&old, &next, 79_998, 80_000));
        assert!(!retains_selection(&old, &next, 79_999, 80_000));
    }
}
