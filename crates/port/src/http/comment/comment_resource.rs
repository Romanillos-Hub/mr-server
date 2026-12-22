//! `CommentResource` of `api/openapi/comment.yaml`.
use app::io::CommentView;
use common::jsonapi::{Resource, ResourceType, ToOne};
use serde::Serialize;
use time::OffsetDateTime;

use crate::http::video::VIDEOS;

/// `state` is read-only for everyone, an admin included: it changes with
/// `approve` and `unapprove`.
pub(super) const COMMENTS: ResourceType = ResourceType {
    name: "comments",
    read_only: &["state", "createdAt", "updatedAt"],
};

pub(super) type CommentResource = Resource<CommentAttributes, CommentRelationships>;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CommentAttributes {
    name: String,
    text: String,
    state: &'static str,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

#[derive(Debug, Serialize)]
pub(super) struct CommentRelationships {
    video: ToOne,
}

pub(super) fn comment_resource(comment: CommentView) -> CommentResource {
    let attributes = CommentAttributes {
        name: comment.name,
        text: comment.text,
        state: comment.state.as_str(),
        created_at: comment.created_at,
        updated_at: comment.updated_at,
    };
    Resource::new(&COMMENTS, comment.id, attributes).with_relationships(CommentRelationships {
        video: ToOne::new(&VIDEOS, comment.video_id),
    })
}
