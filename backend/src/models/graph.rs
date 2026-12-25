use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::models::{
    circles::CircleWithCount,
    people::{Person, PersonSummary},
    unions::{UnionChildRecord, UnionRecord},
};

#[derive(Debug, Clone, Deserialize, IntoParams)]
pub struct FamilyGraphQuery {
    pub root_person_id: Option<Uuid>,
    pub up_depth: Option<i32>,
    pub down_depth: Option<i32>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FamilyGraphResponse {
    pub root_person_id: Option<Uuid>,
    pub people: Vec<Person>,
    pub unions: Vec<UnionRecord>,
    pub union_children: Vec<UnionChildRecord>,
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
pub struct NetworkGraphQuery {
    /// Comma-separated circle UUIDs to filter nodes by membership.
    pub circle_ids: Option<String>,
    /// Whether to include family union/parent-child links (default true).
    pub include_family: Option<bool>,
    /// Minimum closeness (1..=5) for social relationships.
    pub min_closeness: Option<i16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum NetworkEdgeCategory {
    Family,
    Romantic,
    Social,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct NetworkNode {
    pub person: Person,
    pub circle_ids: Vec<Uuid>,
    pub degree: i32,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct NetworkEdge {
    pub id: String,
    pub source: Uuid,
    pub target: Uuid,
    pub category: NetworkEdgeCategory,
    pub relation_type: String,
    pub label: String,
    pub is_directed: bool,
    pub closeness: Option<i16>,
    pub how_we_met: Option<String>,
    pub since_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct NetworkGraphResponse {
    pub nodes: Vec<NetworkNode>,
    pub edges: Vec<NetworkEdge>,
    pub circles: Vec<CircleWithCount>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PathScope {
    #[default]
    All,
    Family,
    Social,
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
pub struct ShortestPathQuery {
    pub from: Uuid,
    pub to: Uuid,
    pub scope: Option<PathScope>,
    pub max_depth: Option<i32>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PathEdge {
    pub category: NetworkEdgeCategory,
    pub relation_type: String,
    pub label: String,
    pub how_we_met: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PathStep {
    pub person: PersonSummary,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edge: Option<PathEdge>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ShortestPathResponse {
    pub found: bool,
    pub degrees: Option<i32>,
    pub steps: Vec<PathStep>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct GraphStatsResponse {
    pub total_people: i64,
    pub living_people: i64,
    pub deceased_people: i64,
    pub total_unions: i64,
    pub total_relationships: i64,
    pub dating_relationships: i64,
    pub total_circles: i64,
}
