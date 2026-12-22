//! Where organizations and memberships are kept: `OrganizationRepository`
//! (domain) and `OrganizationReadModel` (app), one implementation per backend.
mod organization_libsql_repository;
mod organization_memory_repository;

pub use organization_libsql_repository::OrganizationLibsqlRepository;
pub use organization_memory_repository::OrganizationMemoryRepository;
