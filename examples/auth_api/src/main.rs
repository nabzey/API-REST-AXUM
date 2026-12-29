mod task;

use framework_axum::{
    auth::{
        AuthService, Config, LoginAttemptRepository, PasswordHasher, TokenRepository, TokenService,
        UserRepository,
        http::{ApiDoc, build_router},
        postgres::{
            PostgresLoginAttemptRepository, PostgresTokenRepository, PostgresUserRepository,
            migrator,
        },
        security::{Argon2Hasher, JwtService},
    },
    framework::{Framework, FrameworkConfig},
};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use utoipa::OpenApi;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().init();
    let config = Config::from_env().map_err(std::io::Error::other)?;
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;
    let users: Arc<dyn UserRepository> = Arc::new(PostgresUserRepository::new(pool.clone()));
    let tokens: Arc<dyn TokenRepository> = Arc::new(PostgresTokenRepository::new(pool.clone()));
    let login_attempts: Arc<dyn LoginAttemptRepository> =
        Arc::new(PostgresLoginAttemptRepository::new(pool.clone()));
    let hasher: Arc<dyn PasswordHasher> = Arc::new(Argon2Hasher);
    let auth_config = config.auth.clone();
    let jwt: Arc<dyn TokenService> = Arc::new(JwtService::try_new(config.jwt_secret)?);
    let auth = Arc::new(AuthService::with_login_attempt_repository(
        users,
        tokens,
        hasher,
        jwt,
        login_attempts,
        auth_config,
    )?);
    let app = build_router(auth.clone()).merge(task::routes(pool.clone(), auth.token_service()));
    migrator().run(&pool).await?;
    let mut example_migrator = sqlx::migrate!("./migrations");
    example_migrator.dangerous_set_table_name("framework_axum_example_migrations");
    example_migrator.run(&pool).await?;
    let bind_address = config.bind_address.parse()?;
    let server = Framework::new(FrameworkConfig::new(bind_address))
        .merge(app)
        .swagger(ApiDoc::openapi().merge_from(task::TaskApiDoc::openapi()));
    server.serve().await?;
    Ok(())
}
