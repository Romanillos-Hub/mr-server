//! Where notes are kept: `NoteRepository` (domain) and `NoteReadModel`
//! (app), one implementation per backend. Memory is the fake of component
//! tests; all of them pass the same contract suite (`tests/it/note.rs`).
mod note_libsql_repository;
mod note_memory_repository;

pub use note_libsql_repository::NoteLibsqlRepository;
pub use note_memory_repository::NoteMemoryRepository;
