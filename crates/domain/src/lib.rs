//! The business rules, one module per aggregate (`video.rs` + `video/`), one
//! file per concept: `video.rs` holds the entity (private fields, getters)
//! and re-exports the rest; `video/factory.rs` its constructors (`Video::add`
//! for the business, `Video::rehydrate` for repositories); `video/update.rs`
//! the changes; then a file per value object, the access policy, events,
//! errors and the repository trait it is stored through. No I/O.
mod admins_only;
pub mod comment;
pub mod identity;
pub mod link;
mod old_id;
pub mod video;
mod web_address;
mod written_text;

pub use self::{
    admins_only::{AdminsOnly, must_be_admin},
    web_address::{WebAddress, WebAddressError},
};
pub use common::{
    auth::{Actor, Role, UserId, Viewer},
    error::{BoxError, DomainError, ErrorKind},
};
