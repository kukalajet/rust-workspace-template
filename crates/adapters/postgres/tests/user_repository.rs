//! Runs against a real PostgreSQL database.
//!
//! Needs `DATABASE_URL` (see `.env.example`). Each test gets its own
//! fresh database with all migrations applied, created and dropped by `sqlx::test`.

// Helpers here are test code too: a panic is how a test fails.
#![allow(clippy::unwrap_used)]

use std::time::{Duration, SystemTime};

use domain::{
    model::{Email, User},
    services::{RepositoryError, UserRepository},
};
use postgres::PgUserRepository;
use sqlx::PgPool;

fn user(email: &str) -> User {
    User {
        email: Email::parse(email).unwrap(),
        registered_at: SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000),
    }
}

#[sqlx::test]
async fn inserts_a_new_user(pool: PgPool) {
    let repository = PgUserRepository::new(pool.clone());

    repository.insert(&user("jane@example.com")).await.unwrap();

    let (email, registered_at): (String, time::OffsetDateTime) =
        sqlx::query_as("SELECT email, registered_at FROM users")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(email, "jane@example.com");
    assert_eq!(
        SystemTime::from(registered_at),
        user("jane@example.com").registered_at
    );
}

#[sqlx::test]
async fn rejects_a_duplicate_email(pool: PgPool) {
    let repository = PgUserRepository::new(pool);
    repository.insert(&user("jane@example.com")).await.unwrap();

    let result = repository.insert(&user("jane@example.com")).await;

    assert!(matches!(result, Err(RepositoryError::Conflict)));
}

#[sqlx::test]
async fn reports_an_unreachable_database_as_unavailable(pool: PgPool) {
    pool.close().await;
    let repository = PgUserRepository::new(pool);

    let result = repository.insert(&user("jane@example.com")).await;

    assert!(matches!(result, Err(RepositoryError::Unavailable(_))));
}
