use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, patch, post},
    Json, Router,
};
use uuid::Uuid;

use crate::{
    auth::session::AuthUser,
    error::AppResult,
    models::circles::{
        AddCircleMembersRequest, CircleWithCount, CreateCircleRequest, PersonCircleLink,
        UpdateCircleRequest,
    },
    services::circles as circles_service,
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_circles).post(create_circle))
        .route("/{id}", patch(update_circle).delete(delete_circle))
        .route("/{id}/members", post(add_circle_members))
        .route("/{id}/members/{person_id}", delete(remove_circle_member))
}

#[utoipa::path(
    get,
    path = "/api/v1/circles",
    tag = "Circles",
    responses(
        (status = 200, description = "List of circles with member counts", body = [CircleWithCount]),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn list_circles(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<Vec<CircleWithCount>>> {
    let circles = circles_service::list_circles(&state.db, user.user_id).await?;
    Ok(Json(circles))
}

#[utoipa::path(
    post,
    path = "/api/v1/circles",
    tag = "Circles",
    request_body = CreateCircleRequest,
    responses(
        (status = 201, description = "Created circle", body = CircleWithCount),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 409, description = "Duplicate circle name", body = crate::error::ErrorResponse)
    )
)]
pub async fn create_circle(
    State(state): State<AppState>,
    user: AuthUser,
    Json(payload): Json<CreateCircleRequest>,
) -> AppResult<(StatusCode, Json<CircleWithCount>)> {
    let circle = circles_service::create_circle(&state.db, user.user_id, payload).await?;
    Ok((StatusCode::CREATED, Json(circle)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/circles/{id}",
    tag = "Circles",
    params(("id" = Uuid, Path, description = "Circle ID")),
    request_body = UpdateCircleRequest,
    responses(
        (status = 200, description = "Updated circle", body = CircleWithCount),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Circle not found", body = crate::error::ErrorResponse),
        (status = 409, description = "Duplicate circle name", body = crate::error::ErrorResponse)
    )
)]
pub async fn update_circle(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateCircleRequest>,
) -> AppResult<Json<CircleWithCount>> {
    let circle = circles_service::update_circle(&state.db, user.user_id, id, payload).await?;
    Ok(Json(circle))
}

#[utoipa::path(
    delete,
    path = "/api/v1/circles/{id}",
    tag = "Circles",
    params(("id" = Uuid, Path, description = "Circle ID")),
    responses(
        (status = 204, description = "Deleted circle"),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Circle not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn delete_circle(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    circles_service::delete_circle(&state.db, user.user_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/circles/{id}/members",
    tag = "Circles",
    params(("id" = Uuid, Path, description = "Circle ID")),
    request_body = AddCircleMembersRequest,
    responses(
        (status = 200, description = "Added circle members", body = [PersonCircleLink]),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Circle or person not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn add_circle_members(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<AddCircleMembersRequest>,
) -> AppResult<Json<Vec<PersonCircleLink>>> {
    let links = circles_service::add_members(&state.db, user.user_id, id, payload).await?;
    Ok(Json(links))
}

#[utoipa::path(
    delete,
    path = "/api/v1/circles/{id}/members/{person_id}",
    tag = "Circles",
    params(
        ("id" = Uuid, Path, description = "Circle ID"),
        ("person_id" = Uuid, Path, description = "Person ID")
    ),
    responses(
        (status = 204, description = "Removed person from circle"),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Circle membership not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn remove_circle_member(
    State(state): State<AppState>,
    user: AuthUser,
    Path((id, person_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    circles_service::remove_member(&state.db, user.user_id, id, person_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
