//! What a link says, on its own or inside a video: `component/link_content.yaml`.
use app::io::LinkContentView;
use common::error::InvalidAttributes;
use domain::{
    WebAddress,
    link::{LinkContent, LinkDescription, LinkIcon, LinkKind, LinkName},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::http) struct LinkContentAttributes {
    kind: String,
    name: String,
    icon: String,
    href: String,
    /// `null` when there is none.
    description: Option<String>,
}

impl From<LinkContentView> for LinkContentAttributes {
    fn from(link: LinkContentView) -> Self {
        Self {
            kind: link.kind,
            name: link.name,
            icon: link.icon,
            href: link.href,
            description: link.description,
        }
    }
}

/// A whole link as a client sends it.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in crate::http) struct SentLinkContent {
    kind: String,
    name: String,
    icon: String,
    href: String,
    /// Absent, `null` and blank are the same here: none.
    description: Option<String>,
}

impl SentLinkContent {
    /// `within` is where it is among the attributes: nothing, or
    /// `videoLinks/0/`.
    pub(in crate::http) fn check(
        &self,
        within: &str,
        invalid: &mut InvalidAttributes,
    ) -> Option<LinkContent> {
        let description = self.description.as_deref().unwrap_or("");
        let kind = invalid.check(&format!("{within}kind"), LinkKind::new(&self.kind));
        let name = invalid.check(&format!("{within}name"), LinkName::new(&self.name));
        let icon = invalid.check(&format!("{within}icon"), LinkIcon::new(&self.icon));
        let href = invalid.check(&format!("{within}href"), WebAddress::new(&self.href));
        let description = LinkDescription::optional(description);
        let description = invalid.check(&format!("{within}description"), description);
        Some(LinkContent {
            kind: kind?,
            name: name?,
            icon: icon?,
            href: href?,
            description: description?,
        })
    }
}
