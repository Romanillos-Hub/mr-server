use super::VideoError;

/// Trimmed, 1 to 120 characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoTitle(String);

impl VideoTitle {
    pub const MAX_CHARS: usize = 120;

    pub fn new(raw: &str) -> Result<Self, VideoError> {
        let text = raw.trim();
        if text.is_empty() {
            Err(VideoError::TitleRequired)
        } else if text.chars().count() > Self::MAX_CHARS {
            Err(VideoError::TitleTooLong)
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
        assert_eq!(VideoTitle::new(" Sí\n").unwrap().as_str(), "Sí");
        let of = |letters| VideoTitle::new(&"ñ".repeat(letters));
        assert!(of(VideoTitle::MAX_CHARS).is_ok());
        assert!(matches!(of(0), Err(VideoError::TitleRequired)));
        assert!(matches!(
            of(VideoTitle::MAX_CHARS + 1),
            Err(VideoError::TitleTooLong)
        ));
    }
}
