//! Queries return data and change nothing. They return the read types of
//! `crate::io` (public fields; not domain entities, not `OpenAPI` types)
//! from a read-model trait declared here, by its consumer, and implemented
//! by an adapter with whatever SQL is fastest.
mod follow_old_link_address;
mod follow_old_video_address;
mod follow_video_qr;
mod get_activity;
mod get_comment;
mod get_file;
mod get_file_content;
mod get_link;
mod get_me;
mod get_membership;
mod get_note;
mod get_organization;
mod get_sign_up;
mod get_video;
mod list_activities;
mod list_comments;
mod list_files;
mod list_links;
mod list_memberships;
mod list_notes;
mod list_organizations;
mod list_sign_ups;
mod list_videos;

pub use follow_old_link_address::{FollowOldLinkAddress, FollowOldLinkAddressHandler};
pub use follow_old_video_address::{FollowOldVideoAddress, FollowOldVideoAddressHandler};
pub use follow_video_qr::{FollowVideoQr, FollowVideoQrHandler};
pub use get_activity::{ActivityDetail, GetActivity, GetActivityHandler};
pub use get_comment::{GetComment, GetCommentHandler};
pub use get_file::{GetFile, GetFileHandler};
pub use get_file_content::{GetFileContent, GetFileContentHandler};
pub use get_link::{GetLink, GetLinkHandler};
pub use get_me::{GetMe, GetMeHandler};
pub use get_membership::{GetMembership, GetMembershipHandler};
pub use get_note::{GetNote, GetNoteHandler};
pub use get_organization::{GetOrganization, GetOrganizationHandler};
pub use get_sign_up::{GetSignUp, GetSignUpHandler};
pub use get_video::{GetVideo, GetVideoHandler};
pub use list_activities::{ActivityList, ListActivities, ListActivitiesHandler};
pub use list_comments::{CommentList, ListComments, ListCommentsHandler};
pub use list_files::{ListFiles, ListFilesHandler};
pub use list_links::{ListLinks, ListLinksHandler};
pub use list_memberships::{ListMemberships, ListMembershipsHandler};
pub use list_notes::{ListNotes, ListNotesHandler};
pub use list_organizations::{ListOrganizations, ListOrganizationsHandler};
pub use list_sign_ups::{ListSignUps, ListSignUpsHandler, SignUpList};
pub use list_videos::{ListVideos, ListVideosHandler};

use crate::io::{
    ActivityView, CommentView, FileView, LinkView, MembershipView, NoteView, OrganizationView,
    SignUpView, VideoView,
};

use common::paginate::{Page, PageRequest, SortField, SortedCursor, SortedRequest};
use domain::{
    Actor, Viewer,
    activity::{ActivityError, ActivityId, ActivityState, SignUpId},
    comment::{CommentError, CommentId, CommentState},
    file::{FileError, FileId},
    link::{LinkError, LinkId},
    note::{NoteError, NoteId},
    organization::{Member, MembershipId, OrganizationError},
    video::{QrCode, VideoError, VideoId},
};

#[async_trait::async_trait]
pub trait NoteReadModel: Send + Sync {
    /// The notes `actor` may see, most recently updated first (ties: newest
    /// id first). Authorization for collections is a filter in the query
    /// itself: own notes, or every note for an admin.
    /// One page: the ones after `page.after()`.
    async fn visible_to(
        &self,
        actor: &Actor,
        page: PageRequest,
    ) -> Result<Page<NoteView>, NoteError>;

    /// `NotFound` if missing or not visible to `actor` (checked with the
    /// domain's `may_access` after loading).
    async fn by_id(&self, id: NoteId, actor: &Actor) -> Result<NoteView, NoteError>;
}

#[async_trait::async_trait]
pub trait FileReadModel: Send + Sync {
    /// The files `actor` may see, most recently changed first (ties: newest
    /// id first). Authorization for collections is a filter in the query
    /// itself: own files, or every file for an admin.
    /// One page: the ones after `page.after()`.
    async fn visible_to(
        &self,
        actor: &Actor,
        page: PageRequest,
    ) -> Result<Page<FileView>, FileError>;

    /// `NotFound` if missing or not visible to `actor` (checked with the
    /// domain's `may_access` after loading).
    async fn by_id(&self, id: FileId, actor: &Actor) -> Result<FileView, FileError>;
}

#[async_trait::async_trait]
pub trait OrganizationReadModel: Send + Sync {
    /// The organizations `actor` belongs to (every one, for an administrator),
    /// newest first.
    async fn organizations_of(
        &self,
        actor: &Actor,
        page: PageRequest,
    ) -> Result<Page<OrganizationView>, OrganizationError>;

    async fn organization(&self, member: &Member) -> Result<OrganizationView, OrganizationError>;

    /// Everyone in the member's organization, newest first.
    async fn memberships(
        &self,
        member: &Member,
        page: PageRequest,
    ) -> Result<Page<MembershipView>, OrganizationError>;

    async fn membership(
        &self,
        member: &Member,
        id: MembershipId,
    ) -> Result<MembershipView, OrganizationError>;

    /// The ones that still exist, in no particular order: what an `include`
    /// brings, in one query. Only for ids read from rows the actor may see.
    async fn memberships_by_id(
        &self,
        ids: &[MembershipId],
    ) -> Result<Vec<MembershipView>, OrganizationError>;
}

/// What the list of activities can be ordered by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivitySort {
    StartsAt,
    Title,
}

impl SortField for ActivitySort {
    const ALL: &'static [(&'static str, Self)] =
        &[("startsAt", Self::StartsAt), ("title", Self::Title)];

    fn is_text(self) -> bool {
        self == Self::Title
    }
}

#[async_trait::async_trait]
pub trait ActivityReadModel: Send + Sync {
    /// The activities of the member's organization, in the order asked for.
    /// Drafts only for managers.
    async fn activities(
        &self,
        member: &Member,
        state: Option<ActivityState>,
        page: &SortedRequest<ActivitySort>,
    ) -> Result<Page<ActivityView, SortedCursor>, ActivityError>;

    async fn activity(
        &self,
        member: &Member,
        id: ActivityId,
    ) -> Result<ActivityView, ActivityError>;

    /// As `OrganizationReadModel::memberships_by_id`.
    async fn activities_by_id(
        &self,
        ids: &[ActivityId],
    ) -> Result<Vec<ActivityView>, ActivityError>;

    /// What the person signed up for, newest first, in the organizations they
    /// still belong to.
    async fn sign_ups_of(
        &self,
        actor: &Actor,
        page: PageRequest,
    ) -> Result<Page<SignUpView>, ActivityError>;

    /// The sign-ups for one activity, newest first: every one for a manager,
    /// their own for anyone else.
    async fn sign_ups_for(
        &self,
        member: &Member,
        activity: ActivityId,
        page: PageRequest,
    ) -> Result<Page<SignUpView>, ActivityError>;

    async fn sign_up(&self, member: &Member, id: SignUpId) -> Result<SignUpView, ActivityError>;
}

/// What the lists of videos, links and comments can be ordered by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreationSort {
    CreatedAt,
}

impl SortField for CreationSort {
    const ALL: &'static [(&'static str, Self)] = &[("createdAt", Self::CreatedAt)];

    fn is_text(self) -> bool {
        false
    }
}

/// Everyone sees every video.
#[async_trait::async_trait]
pub trait VideoReadModel: Send + Sync {
    async fn list(
        &self,
        page: &SortedRequest<CreationSort>,
    ) -> Result<Page<VideoView, SortedCursor>, VideoError>;

    async fn by_id(&self, id: VideoId) -> Result<VideoView, VideoError>;

    async fn by_qr_code(&self, code: &QrCode) -> Result<Option<VideoView>, VideoError>;

    /// The ones that still exist, in no particular order: what an `include`
    /// brings, in one query.
    async fn by_ids(&self, ids: &[VideoId]) -> Result<Vec<VideoView>, VideoError>;
}

/// Everyone sees every link.
#[async_trait::async_trait]
pub trait LinkReadModel: Send + Sync {
    async fn list(
        &self,
        page: &SortedRequest<CreationSort>,
    ) -> Result<Page<LinkView, SortedCursor>, LinkError>;

    async fn by_id(&self, id: LinkId) -> Result<LinkView, LinkError>;
}

#[async_trait::async_trait]
pub trait CommentReadModel: Send + Sync {
    /// The comments `viewer` may see: approved ones, or all for an admin.
    /// `state` and `video` narrow that and never widen it.
    async fn visible_to(
        &self,
        viewer: &Viewer,
        state: Option<CommentState>,
        video: Option<VideoId>,
        page: &SortedRequest<CreationSort>,
    ) -> Result<Page<CommentView, SortedCursor>, CommentError>;

    /// `NotFound` if missing or not visible to `viewer` (the domain's
    /// `can_view`).
    async fn by_id(&self, id: CommentId, viewer: &Viewer) -> Result<CommentView, CommentError>;
}
