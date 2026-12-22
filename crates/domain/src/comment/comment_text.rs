use super::CommentError;

/// What a comment says: trimmed, 1 to 1000 characters. It is text, so markup
/// is kept as it was written and means nothing. Control characters are dropped,
/// except line breaks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentText(String);

impl CommentText {
    pub const MAX_CHARS: usize = 1_000;

    pub fn new(raw: &str) -> Result<Self, CommentError> {
        let text: String = raw
            .chars()
            .filter(|c| *c == '\n' || !c.is_control())
            .collect();
        let text = text.trim();
        if text.is_empty() {
            Err(CommentError::TextRequired)
        } else if text.chars().count() > Self::MAX_CHARS {
            Err(CommentError::TextTooLong)
        } else {
            Ok(Self(text.to_owned()))
        }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // scenario: frenar-los-comentarios-abusivos / Límites de longitud
    #[test]
    fn it_has_a_limit() {
        let of = |letters| CommentText::new(&"ñ".repeat(letters));
        assert!(of(1_000).is_ok());
        assert!(matches!(of(1_001), Err(CommentError::TextTooLong)));
        assert!(matches!(
            CommentText::new(" \n\t"),
            Err(CommentError::TextRequired)
        ));
    }

    // scenario: frenar-los-comentarios-abusivos / El código que alguien escriba se ve como texto
    #[test]
    fn markup_is_text_and_line_breaks_stay() {
        let written = "<b>hola</b> <script>alert(1)</script>\n&amp;";
        assert_eq!(CommentText::new(written).unwrap().as_str(), written);
        assert_eq!(CommentText::new("a\r\nb\0").unwrap().as_str(), "a\nb");
    }
}
