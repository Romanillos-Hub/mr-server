use super::LinkError;

/// What it leads to, in a word: `video`, `document`, `link`. Trimmed, 1 to 50
/// characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkKind(String);

impl LinkKind {
    pub const MAX_CHARS: usize = 50;

    pub fn new(raw: &str) -> Result<Self, LinkError> {
        let text = raw.trim();
        if text.is_empty() {
            Err(LinkError::KindRequired)
        } else if text.chars().count() > Self::MAX_CHARS {
            Err(LinkError::KindTooLong)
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

    #[test]
    fn it_is_required_and_has_a_limit() {
        assert_eq!(LinkKind::new(" Sí\n").unwrap().as_str(), "Sí");
        let of = |letters| LinkKind::new(&"ñ".repeat(letters));
        assert!(of(LinkKind::MAX_CHARS).is_ok());
        assert!(matches!(of(0), Err(LinkError::KindRequired)));
        assert!(matches!(
            of(LinkKind::MAX_CHARS + 1),
            Err(LinkError::KindTooLong)
        ));
    }
}
