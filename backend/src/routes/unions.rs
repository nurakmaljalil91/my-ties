use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, patch, post},
    Json, Router,
};
use uuid::Uuid;

use crate::{
    auth::session::AuthUser,
    error::AppResult,
    models::unions::{
        AddUnionChildRequest, CreateUnionRequest, UnionChildRecord, UnionRecord,
        UpdateUnionChildRequest, UpdateUnionRequest,
    },
    services::unions as unions_service,
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_unions).post(create_union))
        .route("/{id}", patch(update_union).delete(delete_union))
        .route("/{id}/children", post(add_union_child))
        .route(
            "/{id}/children/{child_id}",
            patch(update_union_child).delete(remove_union_child),
        )
}

#[utoipa::path(
    get,
    path = "/api/v1/unions",
    tag = "Unions",
    responses(
        (status = 200, description = "List of family unions", body = [UnionRecord]),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn list_unions(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<Vec<UnionRecord>>> {
    let unions = unions_service::list_unions(&state.db, user.user_id).await?;
    Ok(Json(unions))
}

#[utoipa::path(
    post,
    path = "/api/v1/unions",
    tag = "Unions",
    request_body = CreateUnionRequest,
    responses(
        (status = 201, description = "Created union", body = UnionRecord),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Partner not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn create_union(
    State(state): State<AppState>,
    user: AuthUser,
    Json(payload): Json<CreateUnionRequest>,
) -> AppResult<(StatusCode, Json<UnionRecord>)> {
    let union = unions_service::create_union(&state.db, user.user_id, payload).await?;
    Ok((StatusCode::CREATED, Json(union)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/unions/{id}",
    tag = "Unions",
    params(("id" = Uuid, Path, description = "Union ID")),
    request_body = UpdateUnionRequest,
    responses(
        (status = 200, description = "Updated union", body = UnionRecord),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Union or partner not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn update_union(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUnionRequest>,
) -> AppResult<Json<UnionRecord>> {
    let union = unions_service::update_union(&state.db, user.user_id, id, payload).await?;
    Ok(Json(union))
}

#[utoipa::path(
    delete,
    path = "/api/v1/unions/{id}",
    tag = "Unions",
    params(("id" = Uuid, Path, description = "Union ID")),
    responses(
        (status = 204, description = "Deleted union"),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Union not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn delete_union(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    unions_service::delete_union(&state.db, user.user_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/unions/{id}/children",
    tag = "Unions",
    params(("id" = Uuid, Path, description = "Union ID")),
    request_body = AddUnionChildRequest,
    responses(
        (status = 201, description = "Added child to union", body = UnionChildRecord),
        (status = 400, description = "Validation or cycle error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Union or child not found", body = crate::error::ErrorResponse),
        (status = 409, description = "Child already in union", body = crate::error::ErrorResponse)
    )
)]
pub async fn add_union_child(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<AddUnionChildRequest>,
) -> AppResult<(StatusCode, Json<UnionChildRecord>)> {
    let link = unions_service::add_union_child(&state.db, user.user_id, id, payload).await?;
    Ok((StatusCode::CREATED, Json(link)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/unions/{id}/children/{child_id}",
    tag = "Unions",
    params(
        ("id" = Uuid, Path, description = "Union ID"),
        ("child_id" = Uuid, Path, description = "Child person ID")
    ),
    request_body = UpdateUnionChildRequest,
    responses(
        (status = 200, description = "Updated child link", body = UnionChildRecord),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Union child link not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn update_union_child(
    State(state): State<AppState>,
    user: AuthUser,
    Path((id, child_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpdateUnionChildRequest>,
) -> AppResult<Json<UnionChildRecord>> {
    let link =
        unions_service::update_union_child(&state.db, user.user_id, id, child_id, payload).await?;
    Ok(Json(link))
}

#[utoipa::path(
    delete,
    path = "/api/v1/unions/{id}/children/{child_id}",
    tag = "Unions",
    params(
        ("id" = Uuid, Path, description = "Union ID"),
        ("child_id" = Uuid, Path, description = "Child person ID")
    ),
    responses(
        (status = 204, description = "Removed child from union"),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Union child link not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn remove_union_child(
    State(state): State<AppState>,
    user: AuthUser,
    Path((id, child_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    unions_service::remove_union_child(&state.db, user.user_id, id, child_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
