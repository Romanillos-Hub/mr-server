use super::VideoError;

/// The code printed on a place's panel, the last part of its address:
/// unaccented letters, digits, `-` and `_`, so it is written in a path as it
/// is. Capitals count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrCode(String);

impl QrCode {
    pub const MAX_CHARS: usize = 100;

    pub fn new(raw: &str) -> Result<Self, VideoError> {
        let code = raw.trim();
        let fits = (1..=Self::MAX_CHARS).contains(&code.len())
            && code
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if fits {
            Ok(Self(code.to_owned()))
        } else {
            Err(VideoError::QrCodeInvalid)
        }
    }

    /// Blank is the same as none: the place has no panel yet.
    pub fn optional(raw: &str) -> Result<Option<Self>, VideoError> {
        if raw.trim().is_empty() {
            Ok(None)
        } else {
            Self::new(raw).map(Some)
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
    fn a_code_can_be_written_in_an_address() {
        let printed = "af93c5c0-9ced-44fc-a0dc-db2bb70598a2";
        assert_eq!(QrCode::new(printed).unwrap().as_str(), printed);
        assert_eq!(QrCode::optional("  ").unwrap(), None);
        assert!(QrCode::optional(&"a".repeat(100)).unwrap().is_some());
        for wrong in ["", "a/b", "peña", "a b", "a?b", &"a".repeat(101)] {
            assert!(
                matches!(QrCode::new(wrong), Err(VideoError::QrCodeInvalid)),
                "{wrong}"
            );
        }
    }
}
