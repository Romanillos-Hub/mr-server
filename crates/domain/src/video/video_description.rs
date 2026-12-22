use super::VideoError;
use crate::written_text::lines;

/// Text with line breaks: trimmed, 1 to 10 000 characters, some of
/// them visible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoDescription(String);

impl VideoDescription {
    pub const MAX_CHARS: usize = 10_000;

    pub fn new(raw: &str) -> Result<Self, VideoError> {
        let text = lines(raw);
        if text.is_empty() {
            Err(VideoError::DescriptionRequired)
        } else if text.chars().count() > Self::MAX_CHARS {
            Err(VideoError::DescriptionTooLong)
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

    #[test]
    fn it_is_required_and_has_a_limit() {
        assert_eq!(VideoDescription::new(" Sí\n").unwrap().as_str(), "Sí");
        assert_eq!(VideoDescription::new("a\0\nb").unwrap().as_str(), "a\nb");
        assert!(matches!(
            VideoDescription::new("\u{200B}\n\0"),
            Err(VideoError::DescriptionRequired)
        ));
        let of = |letters| VideoDescription::new(&"ñ".repeat(letters));
        assert!(of(VideoDescription::MAX_CHARS).is_ok());
        assert!(matches!(of(0), Err(VideoError::DescriptionRequired)));
        assert!(matches!(
            of(VideoDescription::MAX_CHARS + 1),
            Err(VideoError::DescriptionTooLong)
        ));
    }
}
