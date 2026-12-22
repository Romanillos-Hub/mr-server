//! Where videos are kept: `VideoRepository` (domain) and `VideoReadModel` (app),
//! one implementation per backend.
mod video_libsql_repository;
mod video_memory_repository;

pub use video_libsql_repository::VideoLibsqlRepository;
pub use video_memory_repository::VideoMemoryRepository;
