use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, patch},
    Json, Router,
};
use uuid::Uuid;

use crate::{
    auth::session::AuthUser,
    error::AppResult,
    models::relationships::{
        CreateRelationshipRequest, ListRelationshipsQuery, RelationshipRecord,
        UpdateRelationshipRequest,
    },
    services::relationships as rel_service,
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_relationships).post(create_relationship))
        .route(
            "/{id}",
            patch(update_relationship).delete(delete_relationship),
        )
}

#[utoipa::path(
    get,
    path = "/api/v1/relationships",
    tag = "Relationships",
    params(ListRelationshipsQuery),
    responses(
        (status = 200, description = "List of social and romantic relationships", body = [RelationshipRecord]),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn list_relationships(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListRelationshipsQuery>,
) -> AppResult<Json<Vec<RelationshipRecord>>> {
    let rows = rel_service::list_relationships(&state.db, user.user_id, query).await?;
    Ok(Json(rows))
}

#[utoipa::path(
    post,
    path = "/api/v1/relationships",
    tag = "Relationships",
    request_body = CreateRelationshipRequest,
    responses(
        (status = 201, description = "Created social or romantic relationship", body = RelationshipRecord),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Person not found", body = crate::error::ErrorResponse),
        (status = 409, description = "Duplicate relationship", body = crate::error::ErrorResponse)
    )
)]
pub async fn create_relationship(
    State(state): State<AppState>,
    user: AuthUser,
    Json(payload): Json<CreateRelationshipRequest>,
) -> AppResult<(StatusCode, Json<RelationshipRecord>)> {
    let created = rel_service::create_relationship(&state.db, user.user_id, payload).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/relationships/{id}",
    tag = "Relationships",
    params(("id" = Uuid, Path, description = "Relationship ID")),
    request_body = UpdateRelationshipRequest,
    responses(
        (status = 200, description = "Updated relationship", body = RelationshipRecord),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Relationship not found", body = crate::error::ErrorResponse),
        (status = 409, description = "Duplicate relationship", body = crate::error::ErrorResponse)
    )
)]
pub async fn update_relationship(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateRelationshipRequest>,
) -> AppResult<Json<RelationshipRecord>> {
    let updated = rel_service::update_relationship(&state.db, user.user_id, id, payload).await?;
    Ok(Json(updated))
}

#[utoipa::path(
    delete,
    path = "/api/v1/relationships/{id}",
    tag = "Relationships",
    params(("id" = Uuid, Path, description = "Relationship ID")),
    responses(
        (status = 204, description = "Deleted relationship"),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Relationship not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn delete_relationship(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    rel_service::delete_relationship(&state.db, user.user_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
