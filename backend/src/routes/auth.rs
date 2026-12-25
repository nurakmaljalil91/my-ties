use axum::{extract::State, http::StatusCode, routing::get, routing::post, Json, Router};
use tower_sessions::Session;

use crate::{
    auth::session::{clear_session, set_session_user, AuthUser},
    error::AppResult,
    models::auth::{AuthUserResponse, LoginRequest, RegisterRequest},
    services::auth as auth_service,
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/me", get(me))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "Auth",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered and session created", body = AuthUserResponse),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 409, description = "Email already registered", body = crate::error::ErrorResponse)
    )
)]
pub async fn register(
    State(state): State<AppState>,
    session: Session,
    Json(payload): Json<RegisterRequest>,
) -> AppResult<(StatusCode, Json<AuthUserResponse>)> {
    let user = auth_service::register(&state.db, payload).await?;
    set_session_user(&session, user.id).await?;
    Ok((StatusCode::CREATED, Json(user)))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Authenticated and session created", body = AuthUserResponse),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Invalid credentials", body = crate::error::ErrorResponse)
    )
)]
pub async fn login(
    State(state): State<AppState>,
    session: Session,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<AuthUserResponse>> {
    let user = auth_service::login(&state.db, payload).await?;
    set_session_user(&session, user.id).await?;
    Ok(Json(user))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "Auth",
    responses(
        (status = 204, description = "Session terminated"),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn logout(_user: AuthUser, session: Session) -> AppResult<StatusCode> {
    clear_session(&session).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/me",
    tag = "Auth",
    responses(
        (status = 200, description = "Current authenticated user", body = AuthUserResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn me(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<AuthUserResponse>> {
    let profile = auth_service::get_me(&state.db, user.user_id).await?;
    Ok(Json(profile))
}
