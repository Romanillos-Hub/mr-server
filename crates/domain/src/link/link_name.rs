use super::LinkError;

/// Trimmed, 1 to 120 characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkName(String);

impl LinkName {
    pub const MAX_CHARS: usize = 120;

    pub fn new(raw: &str) -> Result<Self, LinkError> {
        let text = raw.trim();
        if text.is_empty() {
            Err(LinkError::NameRequired)
        } else if text.chars().count() > Self::MAX_CHARS {
            Err(LinkError::NameTooLong)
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
        assert_eq!(LinkName::new(" Sí\n").unwrap().as_str(), "Sí");
        let of = |letters| LinkName::new(&"ñ".repeat(letters));
        assert!(of(LinkName::MAX_CHARS).is_ok());
        assert!(matches!(of(0), Err(LinkError::NameRequired)));
        assert!(matches!(
            of(LinkName::MAX_CHARS + 1),
            Err(LinkError::NameTooLong)
        ));
    }
}
