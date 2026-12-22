//! The values that adding and editing a video read in the same way.
use common::error::InvalidAttributes;
use domain::video::{Latitude, Longitude, Position, VideoError, VideoLinks};
use serde::Deserialize;

use crate::http::link::SentLinkContent;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct SentPosition {
    latitude: f64,
    longitude: f64,
}

impl SentPosition {
    pub(super) fn check(&self, invalid: &mut InvalidAttributes) -> Option<Position> {
        let latitude = invalid.check("position/latitude", Latitude::new(self.latitude));
        let longitude = invalid.check("position/longitude", Longitude::new(self.longitude));
        Some(Position {
            latitude: latitude?,
            longitude: longitude?,
        })
    }
}

pub(super) fn check_links(
    sent: &[SentLinkContent],
    invalid: &mut InvalidAttributes,
) -> Option<VideoLinks> {
    // Every link is checked, also after a wrong one.
    let checked: Vec<_> = sent
        .iter()
        .enumerate()
        .map(|(place, link)| link.check(&format!("videoLinks/{place}/"), invalid))
        .collect();
    let links = VideoLinks::new(checked.into_iter().collect::<Option<_>>()?);
    let repeated = match links {
        Err(VideoError::LinkRepeated(place)) => place,
        _ => 0,
    };
    invalid.check(&format!("videoLinks/{repeated}/href"), links)
}
