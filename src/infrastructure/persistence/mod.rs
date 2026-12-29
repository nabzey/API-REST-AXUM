pub mod postgres_task_repository;
pub mod postgres_token_repository;
pub mod postgres_user_repository;

/// Migrations PostgreSQL fournies avec le modèle d’authentification.
/// Exécuter avec `MIGRATOR.run(&pool).await?` quand la feature `auth` est active.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");
