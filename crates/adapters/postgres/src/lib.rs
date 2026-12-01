//! Adapters backed by PostgreSQL.

use domain::{
    model::User,
    services::{RepositoryError, UserRepository},
};
use sqlx::{PgPool, migrate::MigrateError};
use time::OffsetDateTime;

/// Applies all pending migrations from `migrations/`.
///
/// # Errors
///
/// Returns an error if a migration fails or the database is unreachable.
pub async fn migrate(pool: &PgPool) -> Result<(), MigrateError> {
    sqlx::migrate!().run(pool).await
}

/// Stores users in the `users` table.
#[derive(Debug, Clone)]
pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl UserRepository for PgUserRepository {
    async fn insert(&self, user: &User) -> Result<(), RepositoryError> {
        let result = sqlx::query("INSERT INTO users (email, registered_at) VALUES ($1, $2)")
            .bind(user.email.as_str())
            .bind(OffsetDateTime::from(user.registered_at))
            .execute(&self.pool)
            .await;

        match result {
            Ok(_) => Ok(()),
            Err(sqlx::Error::Database(err)) if err.is_unique_violation() => {
                Err(RepositoryError::Conflict)
            }
            Err(err) => Err(RepositoryError::Unavailable(Box::new(err))),
        }
    }
}
