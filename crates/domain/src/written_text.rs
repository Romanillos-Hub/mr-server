//! What people write in a field, made fit to be stored: no control characters,
//! trimmed, and nothing at all when nobody would see anything.

/// A line: names and titles. Tabs and line breaks become spaces.
pub(crate) fn one_line(raw: &str) -> String {
    cleaned(raw, |c| match c {
        '\t' | '\n' => Some(' '),
        c => (!c.is_control()).then_some(c),
    })
}

/// Text that keeps its line breaks. Tabs become spaces.
pub(crate) fn lines(raw: &str) -> String {
    cleaned(raw, |c| match c {
        '\t' => Some(' '),
        c => (c == '\n' || !c.is_control()).then_some(c),
    })
}

fn cleaned(raw: &str, keep: impl Fn(char) -> Option<char>) -> String {
    let text: String = raw.chars().filter_map(keep).collect();
    // Only when there is nothing else: inside a text an invisible character
    // means something, as the one that joins the emoji of a family.
    if text.chars().all(|c| c.is_whitespace() || is_invisible(c)) {
        String::new()
    } else {
        text.trim().to_owned()
    }
}

/// Unicode's `Default_Ignorable_Code_Point` (drawn as nothing, on purpose),
/// the marks that go around an annotation, and the empty Braille cell.
fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{AD}' | '\u{34F}' | '\u{61C}' | '\u{115F}'..='\u{1160}' | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180F}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}' | '\u{2800}' | '\u{3164}' | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}' | '\u{FFA0}' | '\u{FFF0}'..='\u{FFFB}' | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}' | '\u{E0000}'..='\u{E0FFF}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_nobody_would_see_is_nothing() {
        for unseen in [
            "",
            " \t\r\n\0",
            "\u{200B}",
            "\u{2060}\u{2060}",
            "\u{3164}",
            " \u{200D}\u{FE0F} \u{FEFF}\n",
            "\u{2800}\u{AD}\u{202E}\u{E0041}",
        ] {
            assert_eq!(one_line(unseen), "", "{unseen:?}");
            assert_eq!(lines(unseen), "", "{unseen:?}");
        }
    }

    #[test]
    fn emoji_stay_as_they_were_written() {
        // A family (joined), a heart (variation selector), a flag (tags).
        for emoji in [
            "👩\u{200D}👩\u{200D}👧",
            "❤\u{FE0F}",
            "🏴\u{E0067}\u{E0062}\u{E0065}\u{E006E}\u{E0067}\u{E007F}",
        ] {
            assert_eq!(one_line(emoji), emoji);
            assert_eq!(lines(emoji), emoji);
        }
    }

    #[test]
    fn a_tab_is_a_space_and_other_controls_are_dropped() {
        assert_eq!(
            one_line("Ada\tLove\0lace\r\nde Romanillos\n"),
            "Ada Lovelace de Romanillos"
        );
        assert_eq!(lines("\ta\tb\0\r\nc\u{85}\n"), "a b\nc");
    }
}
