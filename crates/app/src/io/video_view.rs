use domain::video::{QrCode, Video, VideoId};
use time::OffsetDateTime;

use super::LinkContentView;

/// A video as the queries return it.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoView {
    pub id: VideoId,
    pub title: String,
    pub description: String,
    pub image_url: String,
    pub video_url: String,
    pub latitude: f64,
    pub longitude: f64,
    pub download_url: String,
    pub post_url: String,
    pub qr_code: Option<String>,
    pub links: Vec<LinkContentView>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

impl From<&Video> for VideoView {
    fn from(video: &Video) -> Self {
        let content = video.content();
        Self {
            id: video.id(),
            title: content.title.as_str().to_owned(),
            description: content.description.as_str().to_owned(),
            image_url: content.image_url.as_str().to_owned(),
            video_url: content.video_url.as_str().to_owned(),
            latitude: content.position.latitude.degrees(),
            longitude: content.position.longitude.degrees(),
            download_url: content.download_url.as_str().to_owned(),
            post_url: content.post_url.as_str().to_owned(),
            qr_code: content
                .qr_code
                .as_ref()
                .map(QrCode::as_str)
                .map(str::to_owned),
            links: content.links.iter().map(LinkContentView::from).collect(),
            created_at: video.created_at(),
            updated_at: video.updated_at(),
        }
    }
}
