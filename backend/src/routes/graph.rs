use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};

use crate::{
    auth::session::AuthUser,
    error::AppResult,
    models::graph::{
        FamilyGraphQuery, FamilyGraphResponse, GraphStatsResponse, NetworkGraphQuery,
        NetworkGraphResponse, ShortestPathQuery, ShortestPathResponse,
    },
    services::graph as graph_service,
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/family", get(get_family_graph))
        .route("/network", get(get_network_graph))
        .route("/path", get(get_shortest_path))
        .route("/stats", get(get_graph_stats))
}

#[utoipa::path(
    get,
    path = "/api/v1/graph/family",
    tag = "Graph",
    params(FamilyGraphQuery),
    responses(
        (status = 200, description = "Family tree subgraph", body = FamilyGraphResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Root person not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn get_family_graph(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<FamilyGraphQuery>,
) -> AppResult<Json<FamilyGraphResponse>> {
    let graph = graph_service::get_family_graph(&state.db, user.user_id, query).await?;
    Ok(Json(graph))
}

#[utoipa::path(
    get,
    path = "/api/v1/graph/network",
    tag = "Graph",
    params(NetworkGraphQuery),
    responses(
        (status = 200, description = "Unified social and optional family network graph", body = NetworkGraphResponse),
        (status = 400, description = "Validation error", body = crate::error::ErrorResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn get_network_graph(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<NetworkGraphQuery>,
) -> AppResult<Json<NetworkGraphResponse>> {
    let graph = graph_service::get_network_graph(&state.db, user.user_id, query).await?;
    Ok(Json(graph))
}

#[utoipa::path(
    get,
    path = "/api/v1/graph/path",
    tag = "Graph",
    params(ShortestPathQuery),
    responses(
        (status = 200, description = "Shortest connection path between two people", body = ShortestPathResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse),
        (status = 404, description = "Start or target person not found", body = crate::error::ErrorResponse)
    )
)]
pub async fn get_shortest_path(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ShortestPathQuery>,
) -> AppResult<Json<ShortestPathResponse>> {
    let path = graph_service::get_shortest_path(&state.db, user.user_id, query).await?;
    Ok(Json(path))
}

#[utoipa::path(
    get,
    path = "/api/v1/graph/stats",
    tag = "Graph",
    responses(
        (status = 200, description = "Graph summary counts", body = GraphStatsResponse),
        (status = 401, description = "Not authenticated", body = crate::error::ErrorResponse)
    )
)]
pub async fn get_graph_stats(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<GraphStatsResponse>> {
    let stats = graph_service::get_graph_stats(&state.db, user.user_id).await?;
    Ok(Json(stats))
}
