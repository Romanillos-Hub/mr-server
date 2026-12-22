use super::CommentError;

/// Who signs a comment: one line, trimmed, 1 to 50 characters. Control
/// characters are dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentName(String);

impl CommentName {
    pub const MAX_CHARS: usize = 50;

    pub fn new(raw: &str) -> Result<Self, CommentError> {
        let text: String = raw.chars().filter(|c| !c.is_control()).collect();
        let text = text.trim();
        if text.is_empty() {
            Err(CommentError::NameRequired)
        } else if text.chars().count() > Self::MAX_CHARS {
            Err(CommentError::NameTooLong)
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
        let of = |letters| CommentName::new(&"ñ".repeat(letters));
        assert!(of(50).is_ok());
        assert!(matches!(of(51), Err(CommentError::NameTooLong)));
        assert!(matches!(
            CommentName::new(" \n\t"),
            Err(CommentError::NameRequired)
        ));
    }

    #[test]
    fn it_is_one_line() {
        assert_eq!(CommentName::new(" Ada\r\n\0 ").unwrap().as_str(), "Ada");
    }
}
