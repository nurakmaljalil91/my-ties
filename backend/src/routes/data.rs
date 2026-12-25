use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};

use crate::{
    auth::session::AuthUser,
    error::AppResult,
    models::data::{ExportBundle, ImportGedcomRequest, ImportSummary},
    services::data as data_service,
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/export/json", get(export_json))
        .route("/import/json", post(import_json))
        .route("/export/gedcom", get(export_gedcom))
        .route("/import/gedcom", post(import_gedcom))
}

#[utoipa::path(
    get,
    path = "/api/v1/data/export/json",
    tag = "Data",
    responses(
        (status = 200, description = "Lossless JSON backup of the user's graph", body = ExportBundle),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn export_json(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let bundle = data_service::export_json(&state.db, user.user_id).await?;
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"my-ties-backup.json\""),
    );
    Ok((headers, Json(bundle)))
}

#[utoipa::path(
    post,
    path = "/api/v1/data/import/json",
    tag = "Data",
    request_body = ExportBundle,
    responses(
        (status = 200, description = "Imported data summary", body = ImportSummary),
        (status = 400, description = "Invalid backup payload", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn import_json(
    State(state): State<AppState>,
    user: AuthUser,
    Json(bundle): Json<ExportBundle>,
) -> AppResult<Json<ImportSummary>> {
    let summary = data_service::import_json(&state.db, user.user_id, bundle).await?;
    Ok(Json(summary))
}

#[utoipa::path(
    get,
    path = "/api/v1/data/export/gedcom",
    tag = "Data",
    responses(
        (status = 200, description = "GEDCOM 5.5.1 family tree file", body = String, content_type = "text/plain"),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn export_gedcom(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let ged = data_service::export_gedcom(&state.db, user.user_id).await?;
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"my-ties-family.ged\""),
    );
    Ok((headers, ged))
}

#[utoipa::path(
    post,
    path = "/api/v1/data/import/gedcom",
    tag = "Data",
    request_body = ImportGedcomRequest,
    responses(
        (status = 200, description = "Imported GEDCOM summary", body = ImportSummary),
        (status = 400, description = "Invalid GEDCOM content", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn import_gedcom(
    State(state): State<AppState>,
    user: AuthUser,
    Json(payload): Json<ImportGedcomRequest>,
) -> AppResult<Json<ImportSummary>> {
    let summary = data_service::import_gedcom(&state.db, user.user_id, &payload.gedcom).await?;
    Ok(Json(summary))
}
