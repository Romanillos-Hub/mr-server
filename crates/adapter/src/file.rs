//! Where file records are kept (the bytes are in storage): `FileRepository`
//! (domain) and `FileReadModel` (app), one implementation per backend, all
//! held to `tests/it/file.rs`.
mod file_libsql_repository;
mod file_memory_repository;

pub use file_libsql_repository::FileLibsqlRepository;
pub use file_memory_repository::FileMemoryRepository;
