pub mod auth;
pub mod config;
pub mod db;
pub mod error;
pub mod models;
pub mod routes;
pub mod services;

use std::path::PathBuf;

use axum::{http::HeaderValue, response::Html, routing::get, Json, Router};
use sqlx::PgPool;
use tower_http::{
    cors::{AllowHeaders, AllowMethods, CorsLayer},
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};
use tower_sessions::{cookie::SameSite, Expiry, SessionManagerLayer};
use tower_sessions_sqlx_store::PostgresStore;
use utoipa::OpenApi;

use crate::{
    error::{ErrorBody, ErrorResponse},
    models::{
        auth::{AuthUserResponse, LoginRequest, RegisterRequest},
        circles::{
            AddCircleMembersRequest, CircleMembershipSummary, CircleWithCount, CreateCircleRequest,
            PersonCircleLink, UpdateCircleRequest,
        },
        data::{ExportBundle, ImportGedcomRequest, ImportSummary},
        events::{
            CreateLifeEventRequest, LifeEventParticipantInput, LifeEventParticipantRecord,
            LifeEventParticipantSummary, LifeEventRecord, LifeEventWithParticipants,
            UpdateLifeEventRequest,
        },
        graph::{
            FamilyGraphResponse, GraphStatsResponse, NetworkEdge, NetworkEdgeCategory,
            NetworkGraphResponse, NetworkNode, PathEdge, PathScope, PathStep, ShortestPathResponse,
        },
        health::HealthResponse,
        people::{
            ContactInfo, CreatePersonRequest, DatePrecision, FamilyLinkSummary,
            PaginatedPeopleResponse, Person, PersonDetailResponse, PersonSummary,
            QuickFamilyRelation, QuickFamilyRequest, QuickFamilyResponse, RelationshipDirection,
            SocialLinkSummary, UpdatePersonRequest,
        },
        relationships::{
            CreateRelationshipRequest, RelationshipRecord, SocialRelationType,
            UpdateRelationshipRequest,
        },
        shares::{
            ContributionStatus, CreateShareLinkRequest, PublicNetworkEdge, PublicPerson,
            PublicShareResponse, PublicUnion, PublicUnionChild, ShareContributionRecord,
            ShareLinkWithCounts, ShareScope, SubmitContributionRequest,
        },
        unions::{
            AddUnionChildRequest, ChildRelationshipKind, CreateUnionRequest, UnionChildRecord,
            UnionRecord, UnionType, UpdateUnionChildRequest, UpdateUnionRequest,
        },
    },
};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub upload_dir: PathBuf,
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "My Ties API",
        version = "0.1.0",
        description = "REST API for mapping family trees and social connections."
    ),
    paths(
        routes::health::health_check,
        routes::auth::register,
        routes::auth::login,
        routes::auth::logout,
        routes::auth::me,
        routes::people::list_people,
        routes::people::create_person,
        routes::people::get_person,
        routes::people::update_person,
        routes::people::delete_person,
        routes::people::quick_family,
        routes::people::upload_avatar,
        routes::people::get_avatar,
        routes::people::delete_avatar,
        routes::unions::list_unions,
        routes::unions::create_union,
        routes::unions::update_union,
        routes::unions::delete_union,
        routes::unions::add_union_child,
        routes::unions::update_union_child,
        routes::unions::remove_union_child,
        routes::relationships::list_relationships,
        routes::relationships::create_relationship,
        routes::relationships::update_relationship,
        routes::relationships::delete_relationship,
        routes::circles::list_circles,
        routes::circles::create_circle,
        routes::circles::update_circle,
        routes::circles::delete_circle,
        routes::circles::add_circle_members,
        routes::circles::remove_circle_member,
        routes::events::list_events,
        routes::events::create_event,
        routes::events::update_event,
        routes::events::delete_event,
        routes::graph::get_family_graph,
        routes::graph::get_network_graph,
        routes::graph::get_shortest_path,
        routes::graph::get_graph_stats,
        routes::data::export_json,
        routes::data::import_json,
        routes::data::export_gedcom,
        routes::data::import_gedcom,
        routes::shares::list_shares,
        routes::shares::create_share,
        routes::shares::revoke_share,
        routes::shares::list_contributions,
        routes::shares::approve_contribution,
        routes::shares::dismiss_contribution,
        routes::shares::get_public_share,
        routes::shares::submit_contribution,
    ),
    components(
        schemas(
            HealthResponse,
            RegisterRequest,
            LoginRequest,
            AuthUserResponse,
            ErrorResponse,
            ErrorBody,
            DatePrecision,
            ContactInfo,
            Person,
            CreatePersonRequest,
            UpdatePersonRequest,
            PaginatedPeopleResponse,
            PersonSummary,
            FamilyLinkSummary,
            RelationshipDirection,
            SocialLinkSummary,
            PersonDetailResponse,
            QuickFamilyRelation,
            QuickFamilyRequest,
            QuickFamilyResponse,
            UnionType,
            ChildRelationshipKind,
            UnionRecord,
            UnionChildRecord,
            CreateUnionRequest,
            UpdateUnionRequest,
            AddUnionChildRequest,
            UpdateUnionChildRequest,
            SocialRelationType,
            RelationshipRecord,
            CreateRelationshipRequest,
            UpdateRelationshipRequest,
            CircleWithCount,
            CircleMembershipSummary,
            PersonCircleLink,
            CreateCircleRequest,
            UpdateCircleRequest,
            AddCircleMembersRequest,
            LifeEventRecord,
            LifeEventParticipantRecord,
            LifeEventParticipantSummary,
            LifeEventWithParticipants,
            LifeEventParticipantInput,
            CreateLifeEventRequest,
            UpdateLifeEventRequest,
            FamilyGraphResponse,
            NetworkEdgeCategory,
            NetworkNode,
            NetworkEdge,
            NetworkGraphResponse,
            PathScope,
            PathEdge,
            PathStep,
            ShortestPathResponse,
            GraphStatsResponse,
            ExportBundle,
            ImportGedcomRequest,
            ImportSummary,
            ShareScope,
            ContributionStatus,
            ShareLinkWithCounts,
            CreateShareLinkRequest,
            PublicPerson,
            PublicUnion,
            PublicUnionChild,
            PublicNetworkEdge,
            PublicShareResponse,
            ShareContributionRecord,
            SubmitContributionRequest,
        )
    ),
    tags(
        (name = "System", description = "Service health and diagnostics"),
        (name = "Auth", description = "Session-cookie authentication"),
        (name = "People", description = "People profiles, avatars, and quick family linking"),
        (name = "Unions", description = "Family partnerships and parent-child links"),
        (name = "Relationships", description = "Social and romantic (boyfriend/girlfriend) ties"),
        (name = "Circles", description = "Custom groups and social clusters"),
        (name = "Events", description = "Life events and shared memories"),
        (name = "Graph", description = "Family tree, social web, pathfinding, and stats"),
        (name = "Data", description = "Lossless JSON and GEDCOM export/import"),
        (name = "Shares", description = "Scoped share links and contribution review"),
        (name = "Public Shares", description = "Read-only privacy-stripped share endpoints")
    )
)]
pub struct ApiDoc;

pub fn build_router(
    state: AppState,
    session_store: PostgresStore,
    session_secure: bool,
    cors_origin: &str,
    static_dir: Option<PathBuf>,
) -> Router {
    let session_layer = SessionManagerLayer::new(session_store)
        .with_http_only(true)
        .with_same_site(SameSite::Lax)
        .with_secure(session_secure)
        .with_expiry(Expiry::OnInactivity(time::Duration::days(14)));

    let cors = CorsLayer::new()
        .allow_origin(
            cors_origin
                .parse::<HeaderValue>()
                .unwrap_or_else(|_| HeaderValue::from_static("http://localhost:5173")),
        )
        .allow_methods(AllowMethods::mirror_request())
        .allow_headers(AllowHeaders::mirror_request())
        .allow_credentials(true);

    let api_v1 = Router::new()
        .nest("/auth", routes::auth::router())
        .nest("/people", routes::people::router())
        .nest("/unions", routes::unions::router())
        .nest("/relationships", routes::relationships::router())
        .nest("/circles", routes::circles::router())
        .nest("/events", routes::events::router())
        .nest("/graph", routes::graph::router())
        .nest("/data", routes::data::router())
        .nest("/shares", routes::shares::owner_router())
        .nest("/public/shares", routes::shares::public_router());

    let mut router = Router::new()
        .route("/health", get(routes::health::health_check))
        .route("/api-docs/openapi.json", get(openapi_json))
        .route("/swagger-ui", get(swagger_ui_html))
        .nest("/api/v1", api_v1);

    if let Some(dir) = static_dir {
        if dir.exists() {
            let index_file = dir.join("index.html");
            tracing::info!(static_dir = %dir.display(), "Serving compiled frontend assets");
            let spa = ServeDir::new(dir).fallback(ServeFile::new(index_file));
            router = router.fallback_service(spa);
        }
    }

    router
        .layer(session_layer)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

async fn swagger_ui_html() -> Html<&'static str> {
    Html(
        r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <title>My Ties API — Swagger UI</title>
    <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5/swagger-ui.css" />
  </head>
  <body>
    <div id="swagger-ui"></div>
    <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
    <script>
      window.ui = SwaggerUIBundle({
        url: '/api-docs/openapi.json',
        dom_id: '#swagger-ui',
      });
    </script>
  </body>
</html>"#,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openapi_spec_serializes_with_expected_paths() {
        let json = ApiDoc::openapi().to_json().unwrap();
        let spec: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(spec["paths"]["/health"].is_object());
        assert!(spec["paths"]["/api/v1/shares"].is_object());
        assert!(spec["paths"]["/api/v1/public/shares/{token}"].is_object());
        assert!(spec["paths"]["/api/v1/public/shares/{token}/contributions"].is_object());
    }
}
