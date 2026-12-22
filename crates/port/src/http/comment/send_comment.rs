//! `POST /comments`: send a comment. Nobody has to sign in, and a token
//! changes nothing, so it is not read.
use app::{command::SendComment, io::CommentView};
use axum::{
    extract::{OriginalUri, State},
    response::Response,
};
use common::{
    error::{ApiError, InvalidAttributes},
    jsonapi::{Document, RequestDocument},
};
use domain::comment::{CommentError, CommentId, CommentName, CommentText};
use serde::Deserialize;

use super::comment_resource::{COMMENTS, comment_resource};
use crate::http::{HttpState, video::VIDEOS};

/// The attributes of `SendCommentDocument`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SendCommentAttributes {
    name: String,
    text: String,
}

pub(super) async fn handle(
    State(state): State<HttpState>,
    OriginalUri(uri): OriginalUri,
    mut document: RequestDocument,
) -> Result<Response, ApiError> {
    let sent = document.relationships(&COMMENTS, &["video"])?;
    let video_id = sent.one("video", &VIDEOS)?;
    let (comment_id, sent): (CommentId, SendCommentAttributes) = document.create(&COMMENTS)?;
    let mut invalid = InvalidAttributes::default();
    let name = invalid.check("name", CommentName::new(&sent.name));
    let text = invalid.check("text", CommentText::new(&sent.text));
    let (Some(name), Some(text)) = (name, text) else {
        return Err(invalid.into());
    };
    let cmd = SendComment {
        comment_id,
        video_id,
        name,
        text,
    };
    let comment = state.app.command.send_comment.handle(cmd).await;
    let comment = comment.map_err(|e| match e {
        CommentError::VideoUnknown => ApiError::from(e).at("/data/relationships/video/data"),
        CommentError::AlreadyExists => ApiError::from(e).at("/data/id"),
        e => e.into(),
    })?;
    Ok(Document::new(comment_resource(CommentView::from(&comment))).created(&uri))
}
