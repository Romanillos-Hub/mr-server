use super::LinkError;
use crate::written_text::lines;

/// Trimmed, at most 500 characters. There may be none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkDescription(String);

impl LinkDescription {
    pub const MAX_CHARS: usize = 500;

    /// Blank is the same as none.
    pub fn optional(raw: &str) -> Result<Option<Self>, LinkError> {
        let text = lines(raw);
        if text.chars().count() > Self::MAX_CHARS {
            Err(LinkError::DescriptionTooLong)
        } else {
            Ok((!text.is_empty()).then_some(Self(text)))
        }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_may_be_missing_and_has_a_limit() {
        assert_eq!(LinkDescription::optional(" ").unwrap(), None);
        assert_eq!(LinkDescription::optional("\u{200B}\0").unwrap(), None);
        let of = |letters| LinkDescription::optional(&"ñ".repeat(letters));
        assert_eq!(of(500).unwrap().unwrap().as_str(), "ñ".repeat(500));
        assert!(matches!(of(501), Err(LinkError::DescriptionTooLong)));
    }
}
