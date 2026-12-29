use framework_axum::{
    application::{
        ports::{
            password_hasher::PasswordHasher, task_repository::TaskRepository,
            token_repository::TokenRepository, token_service::TokenService,
            user_repository::UserRepository,
        },
        services::{auth_service::AuthService, task_service::TaskService},
    },
    config,
    framework::{Framework, FrameworkConfig},
    infrastructure::{
        http::{
            openapi::ApiDoc,
            router::{AppState, build_router},
        },
        persistence::{
            MIGRATOR, postgres_task_repository::PostgresTaskRepository,
            postgres_token_repository::PostgresTokenRepository,
            postgres_user_repository::PostgresUserRepository,
        },
        security::{argon2_hasher::Argon2Hasher, jwt_service::JwtService},
    },
};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use utoipa::OpenApi;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().init();
    let config = config::Config::from_env().map_err(std::io::Error::other)?;
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;
    MIGRATOR.run(&pool).await?;
    let users: Arc<dyn UserRepository> = Arc::new(PostgresUserRepository::new(pool.clone()));
    let tokens: Arc<dyn TokenRepository> = Arc::new(PostgresTokenRepository::new(pool.clone()));
    let tasks: Arc<dyn TaskRepository> = Arc::new(PostgresTaskRepository::new(pool));
    let hasher: Arc<dyn PasswordHasher> = Arc::new(Argon2Hasher);
    let jwt: Arc<dyn TokenService> = Arc::new(JwtService::new(config.jwt_secret));
    let auth = Arc::new(AuthService {
        users,
        tokens,
        hasher,
        jwt,
    });
    let task_service = Arc::new(TaskService { tasks });
    let app = build_router(AppState {
        auth,
        tasks: task_service,
    });
    let bind_address = config.bind_address.parse()?;
    let server = Framework::new(FrameworkConfig::new(bind_address))
        .merge(app)
        .swagger(ApiDoc::openapi());
    tracing::info!(address=%bind_address,"API démarrée");
    server.serve().await?;
    Ok(())
}
