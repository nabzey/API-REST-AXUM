use crate::infrastructure::http::router::AppState;
use axum::{
    extract::{Request, State},
    http::header::AUTHORIZATION,
    middleware::Next,
    response::{IntoResponse, Response},
};

pub async fn bearer_auth(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let token = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));
    let Some(token) = token else {
        return (axum::http::StatusCode::UNAUTHORIZED, "Bearer token requis").into_response();
    };

    match state.auth.jwt.verify_access_token(token) {
        Ok(user_id) => {
            request.extensions_mut().insert(user_id);
            next.run(request).await
        }
        Err(_) => (
            axum::http::StatusCode::UNAUTHORIZED,
            "Token invalide ou expiré",
        )
            .into_response(),
    }
}
