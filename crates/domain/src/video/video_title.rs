use super::VideoError;
use crate::written_text::one_line;

/// One line, trimmed, 1 to 120 characters, some of them visible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoTitle(String);

impl VideoTitle {
    pub const MAX_CHARS: usize = 120;

    pub fn new(raw: &str) -> Result<Self, VideoError> {
        let text = one_line(raw);
        if text.is_empty() {
            Err(VideoError::TitleRequired)
        } else if text.chars().count() > Self::MAX_CHARS {
            Err(VideoError::TitleTooLong)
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
        assert_eq!(VideoTitle::new(" Sí\n").unwrap().as_str(), "Sí");
        assert_eq!(VideoTitle::new("S\0í\tno").unwrap().as_str(), "Sí no");
        for unseen in ["\0", "\u{200B}\u{2060}", "\u{3164}"] {
            assert!(matches!(
                VideoTitle::new(unseen),
                Err(VideoError::TitleRequired)
            ));
        }
        let of = |letters| VideoTitle::new(&"ñ".repeat(letters));
        assert!(of(VideoTitle::MAX_CHARS).is_ok());
        assert!(matches!(of(0), Err(VideoError::TitleRequired)));
        assert!(matches!(
            of(VideoTitle::MAX_CHARS + 1),
            Err(VideoError::TitleTooLong)
        ));
    }
}
