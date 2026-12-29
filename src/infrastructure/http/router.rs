use super::{auth_handler, openapi::health, task_handler};
use crate::application::services::{auth_service::AuthService, task_service::TaskService};
use axum::{
    Router, middleware,
    routing::{get, post},
};
use std::sync::Arc;
#[derive(Clone)]
pub struct AppState {
    pub auth: Arc<AuthService>,
    pub tasks: Arc<TaskService>,
}
pub fn build_router(state: AppState) -> Router {
    let protected = Router::new()
        .route("/auth/me", get(auth_handler::me))
        .route("/tasks", post(task_handler::create).get(task_handler::list))
        .route(
            "/tasks/{id}",
            get(task_handler::get)
                .put(task_handler::update)
                .delete(task_handler::delete),
        )
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            super::middleware::bearer_auth,
        ));
    Router::new()
        .route("/health", get(health))
        .route("/auth/register", post(auth_handler::register))
        .route("/auth/login", post(auth_handler::login))
        .route("/auth/refresh", post(auth_handler::refresh))
        .route("/auth/logout", post(auth_handler::logout))
        .merge(protected)
        .with_state(state)
}
