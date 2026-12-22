//! Commands change state and return at most the aggregate they saved. Named as the business says it
//! (write a note, upload a file...), one per file. The two OAuth grants
//! are the exception that returns data: the tokens they issue.
mod add_link;
mod add_video;
mod approve_comment;
mod bootstrap_admin;
mod create_user;
mod delete_comment;
mod delete_file;
mod delete_link;
mod delete_video;
mod edit_link;
mod edit_video;
mod password_grant;
mod refresh_grant;
mod remove_blob;
mod replace_file;
mod revoke;
mod revoke_all;
mod send_comment;
mod unapprove_comment;
mod upload_file;

pub use add_link::{AddLink, AddLinkHandler};
pub use add_video::{AddVideo, AddVideoHandler};
pub use approve_comment::{ApproveComment, ApproveCommentHandler};
pub use bootstrap_admin::{ADMIN_ROLE, BootstrapAdmin, BootstrapAdminHandler};
pub use create_user::{CreateUser, CreateUserHandler};
pub use delete_comment::{DeleteComment, DeleteCommentHandler};
pub use delete_file::{DeleteFile, DeleteFileHandler};
pub use delete_link::{DeleteLink, DeleteLinkHandler};
pub use delete_video::{DeleteVideo, DeleteVideoHandler};
pub use edit_link::{EditLink, EditLinkHandler};
pub use edit_video::{EditVideo, EditVideoHandler};
pub use password_grant::{PasswordGrant, PasswordGrantHandler};
pub use refresh_grant::{RefreshGrant, RefreshGrantHandler};
pub use remove_blob::{RemoveBlob, RemoveBlobHandler};
pub use replace_file::{ReplaceFile, ReplaceFileHandler};
pub use revoke::{Revoke, RevokeHandler};
pub use revoke_all::{RevokeAll, RevokeAllHandler};
pub use send_comment::{SendComment, SendCommentHandler};
pub use unapprove_comment::{UnapproveComment, UnapproveCommentHandler};
pub use upload_file::{UploadFile, UploadFileHandler};
