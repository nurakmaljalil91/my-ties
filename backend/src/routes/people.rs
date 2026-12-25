use axum::{
    extract::{Multipart, Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use uuid::Uuid;

use crate::{
    auth::session::AuthUser,
    error::{AppError, AppResult},
    models::people::{
        CreatePersonRequest, ListPeopleQuery, PaginatedPeopleResponse, Person,
        PersonDetailResponse, QuickFamilyRequest, QuickFamilyResponse, UpdatePersonRequest,
    },
    services::{avatars as avatar_service, people as people_service, unions as unions_service},
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_people).post(create_person))
        .route(
            "/{id}",
            get(get_person).patch(update_person).delete(delete_person),
        )
        .route("/{id}/quick-family", post(quick_family))
        .route(
            "/{id}/avatar",
            get(get_avatar).post(upload_avatar).delete(delete_avatar),
        )
}

#[utoipa::path(
    get,
    path = "/api/v1/people",
    tag = "People",
    params(ListPeopleQuery),
    responses(
        (status = 200, description = "Paginated list of people", body = PaginatedPeopleResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn list_people(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListPeopleQuery>,
) -> AppResult<Json<PaginatedPeopleResponse>> {
    let result = people_service::list_people(&state.db, user.user_id, query).await?;
    Ok(Json(result))
}

#[utoipa::path(
    post,
    path = "/api/v1/people",
    tag = "People",
    request_body = CreatePersonRequest,
    responses(
        (status = 201, description = "Created person", body = Person),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn create_person(
    State(state): State<AppState>,
    user: AuthUser,
    Json(payload): Json<CreatePersonRequest>,
) -> AppResult<(StatusCode, Json<Person>)> {
    let person = people_service::create_person(&state.db, user.user_id, payload).await?;
    Ok((StatusCode::CREATED, Json(person)))
}

#[utoipa::path(
    get,
    path = "/api/v1/people/{id}",
    tag = "People",
    params(("id" = Uuid, Path, description = "Person ID")),
    responses(
        (status = 200, description = "Full person details and family ties", body = PersonDetailResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Person not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn get_person(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PersonDetailResponse>> {
    let detail = people_service::get_person_detail(&state.db, user.user_id, id).await?;
    Ok(Json(detail))
}

#[utoipa::path(
    patch,
    path = "/api/v1/people/{id}",
    tag = "People",
    params(("id" = Uuid, Path, description = "Person ID")),
    request_body = UpdatePersonRequest,
    responses(
        (status = 200, description = "Updated person", body = Person),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Person not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn update_person(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdatePersonRequest>,
) -> AppResult<Json<Person>> {
    let person = people_service::update_person(&state.db, user.user_id, id, payload).await?;
    Ok(Json(person))
}

#[utoipa::path(
    delete,
    path = "/api/v1/people/{id}",
    tag = "People",
    params(("id" = Uuid, Path, description = "Person ID")),
    responses(
        (status = 204, description = "Deleted person"),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Person not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn delete_person(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    people_service::delete_person(&state.db, user.user_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/people/{id}/quick-family",
    tag = "People",
    params(("id" = Uuid, Path, description = "Anchor person ID")),
    request_body = QuickFamilyRequest,
    responses(
        (status = 201, description = "Attached family member", body = QuickFamilyResponse),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Anchor or target person not found", body = crate::error::ErrorResponse),
        (status = 409, description = "Duplicate link", body = crate::error::ErrorResponse)
    )
)]
pub async fn quick_family(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<QuickFamilyRequest>,
) -> AppResult<(StatusCode, Json<QuickFamilyResponse>)> {
    let result = unions_service::quick_family(&state.db, user.user_id, id, payload).await?;
    Ok((StatusCode::CREATED, Json(result)))
}

#[utoipa::path(
    post,
    path = "/api/v1/people/{id}/avatar",
    tag = "People",
    params(("id" = Uuid, Path, description = "Person ID")),
    responses(
        (status = 200, description = "Uploaded avatar and updated person", body = Person),
        (status = 400, description = "Invalid image file", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Person not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn upload_avatar(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    mut multipart: Multipart,
) -> AppResult<Json<Person>> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::validation(format!("Invalid multipart upload: {e}")))?
    {
        if field.name() == Some("file") || field.file_name().is_some() {
            let bytes = field
                .bytes()
                .await
                .map_err(|e| AppError::validation(format!("Failed to read uploaded file: {e}")))?;
            let person = avatar_service::upload_avatar(
                &state.db,
                &state.upload_dir,
                user.user_id,
                id,
                &bytes,
            )
            .await?;
            return Ok(Json(person));
        }
    }

    Err(AppError::validation(
        "Missing 'file' field in multipart upload.",
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/people/{id}/avatar",
    tag = "People",
    params(("id" = Uuid, Path, description = "Person ID")),
    responses(
        (status = 200, description = "Person avatar image"),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Person or avatar not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn get_avatar(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let (bytes, content_type) =
        avatar_service::read_avatar(&state.db, &state.upload_dir, user.user_id, id).await?;
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, max-age=3600"),
    );
    Ok((headers, bytes))
}

#[utoipa::path(
    delete,
    path = "/api/v1/people/{id}/avatar",
    tag = "People",
    params(("id" = Uuid, Path, description = "Person ID")),
    responses(
        (status = 200, description = "Removed avatar and updated person", body = Person),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Person not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn delete_avatar(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Person>> {
    let person =
        avatar_service::delete_avatar(&state.db, &state.upload_dir, user.user_id, id).await?;
    Ok(Json(person))
}
