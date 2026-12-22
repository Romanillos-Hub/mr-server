//! Where activities and sign-ups are kept: `ActivityRepository` (domain) and
//! `ActivityReadModel` (app), one implementation per backend.
mod activity_libsql_repository;
mod activity_memory_repository;

pub use activity_libsql_repository::ActivityLibsqlRepository;
pub use activity_memory_repository::ActivityMemoryRepository;
