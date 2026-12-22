//! `VideoResource` of `api/openapi/video.yaml`.
use app::io::VideoView;
use common::jsonapi::{Resource, ResourceType};
use serde::Serialize;
use time::OffsetDateTime;

use crate::http::link::LinkContentAttributes;

pub(crate) const VIDEOS: ResourceType = ResourceType {
    name: "videos",
    read_only: &["createdAt", "updatedAt"],
};

pub(crate) type VideoResource = Resource<VideoAttributes>;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VideoAttributes {
    title: String,
    description: String,
    image_url: String,
    video_url: String,
    position: PositionAttributes,
    download_url: String,
    post_url: String,
    /// `null` when the place has no panel.
    qr_code: Option<String>,
    video_links: Vec<LinkContentAttributes>,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

#[derive(Debug, Serialize)]
struct PositionAttributes {
    latitude: f64,
    longitude: f64,
}

pub(crate) fn video_resource(video: VideoView) -> VideoResource {
    let attributes = VideoAttributes {
        title: video.title,
        description: video.description,
        image_url: video.image_url,
        video_url: video.video_url,
        position: PositionAttributes {
            latitude: video.latitude,
            longitude: video.longitude,
        },
        download_url: video.download_url,
        post_url: video.post_url,
        qr_code: video.qr_code,
        video_links: video.links.into_iter().map(Into::into).collect(),
        created_at: video.created_at,
        updated_at: video.updated_at,
    };
    Resource::new(&VIDEOS, video.id, attributes)
}
