//! Where comments are kept: `CommentRepository` (domain) and `CommentReadModel` (app),
//! one implementation per backend.
mod comment_libsql_repository;
mod comment_memory_repository;

pub use comment_libsql_repository::CommentLibsqlRepository;
pub use comment_memory_repository::CommentMemoryRepository;
