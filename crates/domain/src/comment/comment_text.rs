use super::CommentError;
use crate::written_text::lines;

/// What a comment says: trimmed, 1 to 1000 characters, some of them visible. It
/// is text, so markup is kept as it was written and means nothing. Control
/// characters are dropped, except line breaks, and a tab is a space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentText(String);

impl CommentText {
    pub const MAX_CHARS: usize = 1_000;

    pub fn new(raw: &str) -> Result<Self, CommentError> {
        let text = lines(raw);
        if text.is_empty() {
            Err(CommentError::TextRequired)
        } else if text.chars().count() > Self::MAX_CHARS {
            Err(CommentError::TextTooLong)
        } else {
            Ok(Self(text))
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
        assert_eq!(CommentText::new("a\tb").unwrap().as_str(), "a b");
    }

    #[test]
    fn what_nobody_would_see_is_no_text() {
        assert!(matches!(
            CommentText::new("\u{2060}\n\u{3164}"),
            Err(CommentError::TextRequired)
        ));
        let family = "👩\u{200D}👩\u{200D}👧 ❤\u{FE0F}";
        assert_eq!(CommentText::new(family).unwrap().as_str(), family);
    }
}
