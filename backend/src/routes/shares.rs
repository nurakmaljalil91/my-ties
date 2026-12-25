use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post},
    Json, Router,
};
use uuid::Uuid;

use crate::{
    auth::session::AuthUser,
    error::AppResult,
    models::shares::{
        CreateShareLinkRequest, PublicShareResponse, ShareContributionRecord, ShareLinkWithCounts,
        SubmitContributionRequest,
    },
    services::shares as shares_service,
    AppState,
};

pub fn owner_router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_shares).post(create_share))
        .route("/{id}", delete(revoke_share))
        .route("/{id}/contributions", get(list_contributions))
        .route(
            "/{id}/contributions/{contrib_id}/approve",
            post(approve_contribution),
        )
        .route(
            "/{id}/contributions/{contrib_id}/dismiss",
            post(dismiss_contribution),
        )
}

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/{token}", get(get_public_share))
        .route("/{token}/contributions", post(submit_contribution))
}

#[utoipa::path(
    get,
    path = "/api/v1/shares",
    tag = "Shares",
    responses(
        (status = 200, description = "Active share links owned by the current user", body = [ShareLinkWithCounts]),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn list_shares(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<Vec<ShareLinkWithCounts>>> {
    let links = shares_service::list_share_links(&state.db, user.user_id).await?;
    Ok(Json(links))
}

#[utoipa::path(
    post,
    path = "/api/v1/shares",
    tag = "Shares",
    request_body = CreateShareLinkRequest,
    responses(
        (status = 201, description = "Created scoped share link", body = ShareLinkWithCounts),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Root person or circle not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn create_share(
    State(state): State<AppState>,
    user: AuthUser,
    Json(payload): Json<CreateShareLinkRequest>,
) -> AppResult<(StatusCode, Json<ShareLinkWithCounts>)> {
    let created = shares_service::create_share_link(&state.db, user.user_id, payload).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/shares/{id}",
    tag = "Shares",
    params(("id" = Uuid, Path, description = "Share link ID")),
    responses(
        (status = 204, description = "Revoked share link"),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Share link not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn revoke_share(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    shares_service::revoke_share_link(&state.db, user.user_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/shares/{id}/contributions",
    tag = "Shares",
    params(("id" = Uuid, Path, description = "Share link ID")),
    responses(
        (status = 200, description = "Submitted family contributions for review", body = [ShareContributionRecord]),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Share link not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn list_contributions(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<ShareContributionRecord>>> {
    let rows = shares_service::list_contributions(&state.db, user.user_id, id).await?;
    Ok(Json(rows))
}

#[utoipa::path(
    post,
    path = "/api/v1/shares/{id}/contributions/{contrib_id}/approve",
    tag = "Shares",
    params(
        ("id" = Uuid, Path, description = "Share link ID"),
        ("contrib_id" = Uuid, Path, description = "Contribution ID")
    ),
    responses(
        (status = 200, description = "Approved contribution (and added proposed relative)", body = ShareContributionRecord),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Contribution not found", body = crate::error::ErrorResponse),
        (status = 409, description = "Already processed", body = crate::error::ErrorResponse)
    )
)]
pub async fn approve_contribution(
    State(state): State<AppState>,
    user: AuthUser,
    Path((id, contrib_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<ShareContributionRecord>> {
    let updated =
        shares_service::approve_contribution(&state.db, user.user_id, id, contrib_id).await?;
    Ok(Json(updated))
}

#[utoipa::path(
    post,
    path = "/api/v1/shares/{id}/contributions/{contrib_id}/dismiss",
    tag = "Shares",
    params(
        ("id" = Uuid, Path, description = "Share link ID"),
        ("contrib_id" = Uuid, Path, description = "Contribution ID")
    ),
    responses(
        (status = 200, description = "Dismissed contribution", body = ShareContributionRecord),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Contribution not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn dismiss_contribution(
    State(state): State<AppState>,
    user: AuthUser,
    Path((id, contrib_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<ShareContributionRecord>> {
    let updated =
        shares_service::dismiss_contribution(&state.db, user.user_id, id, contrib_id).await?;
    Ok(Json(updated))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/shares/{token}",
    tag = "Public Shares",
    params(("token" = String, Path, description = "Share link token")),
    responses(
        (status = 200, description = "Privacy-stripped read-only shared view", body = PublicShareResponse),
        (status = 404, description = "Share link not found, revoked, or expired", body = crate::error::ErrorResponse)
    )
)]
pub async fn get_public_share(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> AppResult<Json<PublicShareResponse>> {
    let view = shares_service::get_public_share(&state.db, &token).await?;
    Ok(Json(view))
}

#[utoipa::path(
    post,
    path = "/api/v1/public/shares/{token}/contributions",
    tag = "Public Shares",
    params(("token" = String, Path, description = "Share link token")),
    request_body = SubmitContributionRequest,
    responses(
        (status = 201, description = "Submitted family suggestion for owner review", body = ShareContributionRecord),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 403, description = "Contributions disabled for this link", body = crate::error::ErrorResponse),
        (status = 404, description = "Share link not found or expired", body = crate::error::ErrorResponse)
    )
)]
pub async fn submit_contribution(
    State(state): State<AppState>,
    Path(token): Path<String>,
    Json(payload): Json<SubmitContributionRequest>,
) -> AppResult<(StatusCode, Json<ShareContributionRecord>)> {
    let created = shares_service::submit_contribution(&state.db, &token, payload).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
