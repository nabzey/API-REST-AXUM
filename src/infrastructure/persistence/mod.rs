pub mod postgres_login_attempt_repository;
pub mod postgres_token_repository;
pub mod postgres_user_repository;

/// Construit le migrator PostgreSQL du crate avec sa table d’historique dédiée.
pub fn migrator() -> sqlx::migrate::Migrator {
    let mut migrator = sqlx::migrate!("./migrations/auth");
    migrator.dangerous_set_table_name("framework_axum_migrations");
    migrator
}
