//! Event port: handlers that react to events delivered by the outbox, one
//! per file. The server registers them with the dispatcher.
mod remove_unused_content;

pub use remove_unused_content::RemoveUnusedContent;
