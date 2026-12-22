//! Where the general links are kept: `LinkRepository` (domain) and `LinkReadModel` (app),
//! one implementation per backend.
mod link_libsql_repository;
mod link_memory_repository;

pub use link_libsql_repository::LinkLibsqlRepository;
pub use link_memory_repository::LinkMemoryRepository;
