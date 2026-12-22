//! The business rules, one module per aggregate (`note.rs` + `note/`), one
//! file per concept: `note.rs` holds the entity (private fields, getters)
//! and re-exports the rest; `note/factory.rs` its constructors (`Note::write`
//! for the business, `Note::rehydrate` for repositories); `note/update.rs`
//! the changes; then a file per value object, the access policy, events,
//! errors and the repository trait it is stored through. No I/O.
pub mod activity;
mod admins_only;
pub mod comment;
pub mod file;
pub mod identity;
pub mod link;
pub mod note;
mod old_id;
pub mod organization;
pub mod video;
mod web_address;

pub use self::{
    admins_only::{AdminsOnly, must_be_admin},
    web_address::{WebAddress, WebAddressError},
};
pub use common::{
    auth::{Actor, Role, UserId, Viewer},
    error::{BoxError, DomainError, ErrorKind},
};
