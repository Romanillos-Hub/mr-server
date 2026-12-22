//! `POST /videos`: add a video.
use app::{command::AddVideo, io::VideoView};
use axum::{
    extract::{OriginalUri, State},
    response::Response,
};
use common::{
    auth::AuthActor,
    error::{ApiError, InvalidAttributes},
    jsonapi::{Document, RequestDocument},
};
use domain::{
    WebAddress,
    video::{QrCode, VideoContent, VideoDescription, VideoId, VideoTitle},
};
use serde::Deserialize;

use super::{
    located,
    sent_video::{SentPosition, check_links},
    video_resource::{VIDEOS, video_resource},
};
use crate::http::{HttpState, link::SentLinkContent};

/// The attributes of `AddVideoDocument`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AddVideoAttributes {
    title: String,
    description: String,
    image_url: String,
    video_url: String,
    position: SentPosition,
    download_url: String,
    post_url: String,
    /// Absent, `null` and blank are the same here: none.
    qr_code: Option<String>,
    #[serde(default)]
    video_links: Vec<SentLinkContent>,
}

impl AddVideoAttributes {
    fn check(&self, invalid: &mut InvalidAttributes) -> Option<VideoContent> {
        let title = invalid.check("title", VideoTitle::new(&self.title));
        let description = VideoDescription::new(&self.description);
        let description = invalid.check("description", description);
        let image_url = invalid.check("imageUrl", WebAddress::new(&self.image_url));
        let video_url = invalid.check("videoUrl", WebAddress::new(&self.video_url));
        let position = self.position.check(invalid);
        let download_url = invalid.check("downloadUrl", WebAddress::new(&self.download_url));
        let post_url = invalid.check("postUrl", WebAddress::new(&self.post_url));
        let qr_code = QrCode::optional(self.qr_code.as_deref().unwrap_or(""));
        let qr_code = invalid.check("qrCode", qr_code);
        let links = check_links(&self.video_links, invalid);
        Some(VideoContent {
            title: title?,
            description: description?,
            image_url: image_url?,
            video_url: video_url?,
            position: position?,
            download_url: download_url?,
            post_url: post_url?,
            qr_code: qr_code?,
            links: links?,
        })
    }
}

pub(super) async fn handle(
    State(state): State<HttpState>,
    AuthActor(actor): AuthActor,
    OriginalUri(uri): OriginalUri,
    document: RequestDocument,
) -> Result<Response, ApiError> {
    let (video_id, sent): (VideoId, AddVideoAttributes) = document.create(&VIDEOS)?;
    let mut invalid = InvalidAttributes::default();
    let Some(content) = sent.check(&mut invalid) else {
        return Err(invalid.into());
    };
    let cmd = AddVideo {
        video_id,
        actor,
        content,
    };
    let video = state.app.command.add_video.handle(cmd).await;
    let view = VideoView::from(&video.map_err(located)?);
    Ok(Document::new(video_resource(view)).created(&uri))
}
