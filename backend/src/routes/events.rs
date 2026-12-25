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
    models::events::{
        CreateLifeEventRequest, LifeEventWithParticipants, ListLifeEventsQuery,
        UpdateLifeEventRequest,
    },
    services::events as events_service,
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_events).post(create_event))
        .route("/{id}", patch(update_event).delete(delete_event))
}

#[utoipa::path(
    get,
    path = "/api/v1/events",
    tag = "Events",
    params(ListLifeEventsQuery),
    responses(
        (status = 200, description = "Chronological life events with participants", body = [LifeEventWithParticipants]),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn list_events(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListLifeEventsQuery>,
) -> AppResult<Json<Vec<LifeEventWithParticipants>>> {
    let events = events_service::list_events(&state.db, user.user_id, query).await?;
    Ok(Json(events))
}

#[utoipa::path(
    post,
    path = "/api/v1/events",
    tag = "Events",
    request_body = CreateLifeEventRequest,
    responses(
        (status = 201, description = "Created life event", body = LifeEventWithParticipants),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Participant not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn create_event(
    State(state): State<AppState>,
    user: AuthUser,
    Json(payload): Json<CreateLifeEventRequest>,
) -> AppResult<(StatusCode, Json<LifeEventWithParticipants>)> {
    let event = events_service::create_event(&state.db, user.user_id, payload).await?;
    Ok((StatusCode::CREATED, Json(event)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/events/{id}",
    tag = "Events",
    params(("id" = Uuid, Path, description = "Life event ID")),
    request_body = UpdateLifeEventRequest,
    responses(
        (status = 200, description = "Updated life event", body = LifeEventWithParticipants),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Event or participant not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn update_event(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateLifeEventRequest>,
) -> AppResult<Json<LifeEventWithParticipants>> {
    let event = events_service::update_event(&state.db, user.user_id, id, payload).await?;
    Ok(Json(event))
}

#[utoipa::path(
    delete,
    path = "/api/v1/events/{id}",
    tag = "Events",
    params(("id" = Uuid, Path, description = "Life event ID")),
    responses(
        (status = 204, description = "Deleted life event"),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Life event not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn delete_event(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    events_service::delete_event(&state.db, user.user_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
