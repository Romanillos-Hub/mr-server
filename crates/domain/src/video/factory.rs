//! The two ways a `Video` comes into existence: added by an admin, or
//! rehydrated from storage.
use time::OffsetDateTime;

use super::{Video, VideoAdded, VideoContent, VideoError, VideoEvent, VideoId};
use crate::{Actor, must_be_admin};

impl Video {
    pub fn add(
        id: VideoId,
        by: &Actor,
        content: VideoContent,
        now: OffsetDateTime,
    ) -> Result<(Self, Vec<VideoEvent>), VideoError> {
        must_be_admin(by)?;
        let video = Self {
            id,
            content,
            created_at: now,
            updated_at: now,
        };
        let event = VideoEvent::Added(VideoAdded {
            video_id: id,
            added_by: by.id,
        });
        Ok((video, vec![event]))
    }

    /// Rehydration constructor, for repositories only.
    pub fn rehydrate(
        id: VideoId,
        content: VideoContent,
        created_at: OffsetDateTime,
        updated_at: OffsetDateTime,
    ) -> Self {
        Self {
            id,
            content,
            created_at,
            updated_at,
        }
    }
}
