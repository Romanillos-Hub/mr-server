use super::VideoError;
use crate::link::LinkContent;

/// The links of one video, in the order they are shown. No two go to the same
/// address, which is what tells one from another.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VideoLinks(Vec<LinkContent>);

impl VideoLinks {
    pub fn new(links: Vec<LinkContent>) -> Result<Self, VideoError> {
        for (place, link) in links.iter().enumerate() {
            if links[..place].iter().any(|other| other.href == link.href) {
                return Err(VideoError::LinkRepeated(place));
            }
        }
        Ok(Self(links))
    }

    pub fn iter(&self) -> impl Iterator<Item = &LinkContent> {
        self.0.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::link::tests::content;

    // scenario: gestionar-los-enlaces-de-un-video / No se repite la misma dirección en un vídeo
    #[test]
    fn two_links_never_go_to_the_same_address() {
        let (a, b) = ("https://ejemplo.org/romance", "https://ejemplo.org/otra");
        assert!(VideoLinks::new(vec![content("Romance", a), content("Romance", b)]).is_ok());
        let repeated = vec![content("Una", a), content("Dos", b), content("Tres", a)];
        assert!(matches!(
            VideoLinks::new(repeated),
            Err(VideoError::LinkRepeated(2))
        ));
    }
}
