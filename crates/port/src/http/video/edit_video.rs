//! `PATCH /videos/{id}`: change what is sent and keep the rest.
use app::{command::EditVideo, io::VideoView};
use axum::extract::{Path, State, rejection::PathRejection};
use common::{
    auth::AuthActor,
    error::{ApiError, InvalidAttributes},
    jsonapi::{Document, RequestDocument, nullable, present},
};
use domain::{
    WebAddress, WebAddressError,
    video::{QrCode, VideoChanges, VideoDescription, VideoId, VideoTitle},
};
use serde::Deserialize;

use super::{
    located,
    sent_video::{SentPosition, check_links},
    video_resource::{VIDEOS, VideoResource, video_resource},
};
use crate::http::{HttpState, link::SentLinkContent};

/// The attributes of `EditVideoDocument`. `qrCode` is the one that can be
/// emptied, so it tells absent (`None`) from `null` (`Some(None)`).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EditVideoAttributes {
    #[serde(default, deserialize_with = "present")]
    title: Option<String>,
    #[serde(default, deserialize_with = "present")]
    description: Option<String>,
    #[serde(default, deserialize_with = "present")]
    image_url: Option<String>,
    #[serde(default, deserialize_with = "present")]
    video_url: Option<String>,
    #[serde(default, deserialize_with = "present")]
    position: Option<SentPosition>,
    #[serde(default, deserialize_with = "present")]
    download_url: Option<String>,
    #[serde(default, deserialize_with = "present")]
    post_url: Option<String>,
    #[expect(clippy::option_option, reason = "absent, null and a value")]
    #[serde(default, deserialize_with = "nullable")]
    qr_code: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    video_links: Option<Vec<SentLinkContent>>,
}

fn address(sent: Option<&String>) -> Result<Option<WebAddress>, WebAddressError> {
    sent.map(|text| WebAddress::new(text)).transpose()
}

impl EditVideoAttributes {
    fn check(&self, invalid: &mut InvalidAttributes) -> Option<VideoChanges> {
        let title = self.title.as_deref().map(VideoTitle::new).transpose();
        let title = invalid.check("title", title);
        let description = self.description.as_deref();
        let description = description.map(VideoDescription::new).transpose();
        let description = invalid.check("description", description);
        let image_url = invalid.check("imageUrl", address(self.image_url.as_ref()));
        let video_url = invalid.check("videoUrl", address(self.video_url.as_ref()));
        let download_url = invalid.check("downloadUrl", address(self.download_url.as_ref()));
        let post_url = invalid.check("postUrl", address(self.post_url.as_ref()));
        let qr_code = self.qr_code.as_ref();
        let qr_code = qr_code
            .map(|code| QrCode::optional(code.as_deref().unwrap_or("")))
            .transpose();
        let qr_code = invalid.check("qrCode", qr_code);
        // Sent and wrong is `None`; not sent is `Some(None)`.
        let position = match &self.position {
            Some(position) => position.check(invalid).map(Some),
            None => Some(None),
        };
        let links = match &self.video_links {
            Some(links) => check_links(links, invalid).map(Some),
            None => Some(None),
        };
        Some(VideoChanges {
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
    id: Result<Path<VideoId>, PathRejection>,
    document: RequestDocument,
) -> Result<Document<VideoResource>, ApiError> {
    let Path(video_id) = id.map_err(ApiError::invalid_request)?;
    let sent: EditVideoAttributes = document.update(&VIDEOS, video_id)?;
    let mut invalid = InvalidAttributes::default();
    let Some(changes) = sent.check(&mut invalid) else {
        return Err(invalid.into());
    };
    let cmd = EditVideo {
        video_id,
        actor,
        changes,
    };
    let video = state.app.command.edit_video.handle(cmd).await;
    let view = VideoView::from(&video.map_err(located)?);
    Ok(Document::new(video_resource(view)))
}
