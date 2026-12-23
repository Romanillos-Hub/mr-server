//! How a `Video` changes. Who may do it is checked by the repository, before
//! it looks for the video.
use time::OffsetDateTime;

use super::{
    Position, QrCode, Video, VideoContent, VideoDeleted, VideoDescription, VideoEdited, VideoEvent,
    VideoLinks, VideoTitle,
};
use crate::{Actor, WebAddress};

/// What an edit changes; `None` stays as it is, and `Some(None)` takes the QR
/// code away.
#[derive(Debug, Clone, Default)]
pub struct VideoChanges {
    pub title: Option<VideoTitle>,
    pub description: Option<VideoDescription>,
    pub image_url: Option<WebAddress>,
    pub video_url: Option<WebAddress>,
    pub position: Option<Position>,
    pub download_url: Option<WebAddress>,
    pub post_url: Option<WebAddress>,
    pub qr_code: Option<Option<QrCode>>,
    pub links: Option<VideoLinks>,
}

impl Video {
    /// Changing nothing is not an edit.
    pub fn edit(
        &mut self,
        by: &Actor,
        changes: VideoChanges,
        now: OffsetDateTime,
    ) -> Vec<VideoEvent> {
        let old = self.content.clone();
        let edited = VideoContent {
            title: changes.title.unwrap_or(old.title),
            description: changes.description.unwrap_or(old.description),
            image_url: changes.image_url.unwrap_or(old.image_url),
            video_url: changes.video_url.unwrap_or(old.video_url),
            position: changes.position.unwrap_or(old.position),
            download_url: changes.download_url.unwrap_or(old.download_url),
            post_url: changes.post_url.unwrap_or(old.post_url),
            qr_code: changes.qr_code.unwrap_or(old.qr_code),
            links: changes.links.unwrap_or(old.links),
        };
        if edited == self.content {
            return Vec::new();
        }
        self.content = edited;
        self.updated_at = now;
        vec![VideoEvent::Edited(VideoEdited {
            video_id: self.id,
            edited_by: by.id,
        })]
    }

    /// For good, with its links and its comments.
    pub fn delete(&self, by: &Actor) -> Vec<VideoEvent> {
        vec![VideoEvent::Deleted(VideoDeleted {
            video_id: self.id,
            deleted_by: by.id,
        })]
    }
}

#[cfg(test)]
mod tests {
    use time::Duration;

    use super::*;
    use crate::{
        Role, UserId,
        link::tests::content as link,
        video::{Latitude, Longitude, VideoError, VideoId},
    };

    fn person(role: Role) -> Actor {
        Actor {
            id: UserId::generate(),
            role,
        }
    }

    fn lavadero() -> VideoContent {
        let address = |path: &str| WebAddress::new(&format!("https://ejemplo.org/{path}")).unwrap();
        VideoContent {
            title: VideoTitle::new("Lavadero").unwrap(),
            description: VideoDescription::new("Aquí se lavaba.").unwrap(),
            image_url: address("imagen"),
            video_url: address("video"),
            position: Position {
                latitude: Latitude::new(41.25).unwrap(),
                longitude: Longitude::new(-2.59).unwrap(),
            },
            download_url: address("descarga"),
            post_url: address("entrada"),
            qr_code: Some(QrCode::new("codigo-lavadero").unwrap()),
            links: VideoLinks::new(vec![link("Romance", "https://ejemplo.org/r")]).unwrap(),
        }
    }

    #[test]
    fn only_an_admin_adds_one() {
        let now = OffsetDateTime::now_utc();
        let add = |role| Video::add(VideoId::generate(), &person(role), lavadero(), now);
        assert_eq!(add(Role::Admin).unwrap().1.len(), 1);
        assert!(matches!(add(Role::Member), Err(VideoError::AdminsOnly)));
    }

    #[test]
    fn an_edit_keeps_what_it_does_not_mention() {
        let (admin, now) = (person(Role::Admin), OffsetDateTime::now_utc());
        let (mut video, _) = Video::add(VideoId::generate(), &admin, lavadero(), now).unwrap();
        let later = now + Duration::HOUR;
        let same = VideoChanges {
            title: Some(lavadero().title),
            ..Default::default()
        };
        assert_eq!(video.edit(&admin, same, later), []);
        assert_eq!(video.updated_at(), now);

        let changes = VideoChanges {
            description: Some(VideoDescription::new("Otra").unwrap()),
            qr_code: Some(None),
            ..Default::default()
        };
        assert_eq!(video.edit(&admin, changes, later).len(), 1);
        let expected = VideoContent {
            description: VideoDescription::new("Otra").unwrap(),
            qr_code: None,
            ..lavadero()
        };
        assert_eq!(video.content(), &expected);
        assert_eq!((video.created_at(), video.updated_at()), (now, later));
    }
}
