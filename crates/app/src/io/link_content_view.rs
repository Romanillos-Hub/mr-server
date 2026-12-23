use domain::link::{LinkContent, LinkDescription};

/// What a link says: a general one, or one of a video's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkContentView {
    pub kind: String,
    pub name: String,
    pub icon: String,
    pub href: String,
    pub description: Option<String>,
}

impl From<&LinkContent> for LinkContentView {
    fn from(link: &LinkContent) -> Self {
        Self {
            kind: link.kind.as_str().to_owned(),
            name: link.name.as_str().to_owned(),
            icon: link.icon.as_str().to_owned(),
            href: link.href.as_str().to_owned(),
            description: link
                .description
                .as_ref()
                .map(LinkDescription::as_str)
                .map(str::to_owned),
        }
    }
}
