use super::LinkError;

/// The address of an image or the name of an icon: both are in use. Trimmed,
/// 1 to 2048 characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkIcon(String);

impl LinkIcon {
    pub const MAX_CHARS: usize = 2048;

    pub fn new(raw: &str) -> Result<Self, LinkError> {
        let text = raw.trim();
        if text.is_empty() {
            Err(LinkError::IconRequired)
        } else if text.chars().count() > Self::MAX_CHARS {
            Err(LinkError::IconTooLong)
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
        assert_eq!(LinkIcon::new(" Sí\n").unwrap().as_str(), "Sí");
        let of = |letters| LinkIcon::new(&"ñ".repeat(letters));
        assert!(of(LinkIcon::MAX_CHARS).is_ok());
        assert!(matches!(of(0), Err(LinkError::IconRequired)));
        assert!(matches!(
            of(LinkIcon::MAX_CHARS + 1),
            Err(LinkError::IconTooLong)
        ));
    }
}
