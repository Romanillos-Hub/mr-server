//! A video about one place of the village: where it is, the blog post its
//! printed QR panel leads to, and links of its own. Everyone reads it, and
//! only an admin writes it.
use time::OffsetDateTime;

mod error;
mod event;
mod factory;
mod position;
mod qr_code;
mod repository;
mod update;
mod video_description;
mod video_id;
mod video_links;
mod video_title;

pub use self::{
    error::VideoError,
    event::*,
    position::{Latitude, Longitude, Position},
    qr_code::QrCode,
    repository::*,
    update::VideoChanges,
    video_description::VideoDescription,
    video_id::VideoId,
    video_links::VideoLinks,
    video_title::VideoTitle,
};
use crate::WebAddress;

/// What an admin says about a video. Every value is valid on its own and no
/// rule ties two of them.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoContent {
    pub title: VideoTitle,
    pub description: VideoDescription,
    pub image_url: WebAddress,
    pub video_url: WebAddress,
    pub position: Position,
    pub download_url: WebAddress,
    /// Where its QR code leads.
    pub post_url: WebAddress,
    /// `None`: the place has no panel yet.
    pub qr_code: Option<QrCode>,
    pub links: VideoLinks,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Video {
    id: VideoId,
    content: VideoContent,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl Video {
    pub fn id(&self) -> VideoId {
        self.id
    }
    pub fn content(&self) -> &VideoContent {
        &self.content
    }
    pub fn created_at(&self) -> OffsetDateTime {
        self.created_at
    }
    pub fn updated_at(&self) -> OffsetDateTime {
        self.updated_at
    }
}
