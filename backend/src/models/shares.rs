use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::models::{
    graph::NetworkEdgeCategory,
    people::DatePrecision,
    unions::{ChildRelationshipKind, UnionType},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[sqlx(type_name = "share_scope", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ShareScope {
    FamilyBranch,
    Circle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[sqlx(type_name = "contribution_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ContributionStatus {
    Pending,
    Approved,
    Dismissed,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct ShareLinkRecord {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub token: String,
    pub title: String,
    pub scope: ShareScope,
    pub root_person_id: Option<Uuid>,
    pub circle_id: Option<Uuid>,
    pub up_depth: i16,
    pub down_depth: i16,
    pub include_dates: bool,
    pub allow_contributions: bool,
    pub expires_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ShareLinkWithCounts {
    pub id: Uuid,
    pub token: String,
    pub title: String,
    pub scope: ShareScope,
    pub root_person_id: Option<Uuid>,
    pub circle_id: Option<Uuid>,
    pub up_depth: i16,
    pub down_depth: i16,
    pub include_dates: bool,
    pub allow_contributions: bool,
    pub expires_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub pending_contributions: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateShareLinkRequest {
    pub title: String,
    pub scope: ShareScope,
    pub root_person_id: Option<Uuid>,
    pub circle_id: Option<Uuid>,
    pub up_depth: Option<i16>,
    pub down_depth: Option<i16>,
    pub include_dates: Option<bool>,
    pub allow_contributions: Option<bool>,
    pub expires_in_days: Option<i64>,
}

/// Privacy-stripped person DTO for public share views.
/// Deliberately excludes `contact_info`, `bio`, `owner_id`, and `is_self`.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PublicPerson {
    pub id: Uuid,
    pub first_name: String,
    pub last_name: Option<String>,
    pub nickname: Option<String>,
    pub gender: Option<String>,
    pub birth_date: Option<NaiveDate>,
    pub birth_date_precision: DatePrecision,
    pub death_date: Option<NaiveDate>,
    pub death_date_precision: DatePrecision,
    pub is_living: bool,
    pub location: Option<String>,
    pub occupation: Option<String>,
}

/// Privacy-stripped union DTO (notes omitted).
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PublicUnion {
    pub id: Uuid,
    pub partner_a_id: Uuid,
    pub partner_b_id: Option<Uuid>,
    pub union_type: UnionType,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PublicUnionChild {
    pub union_id: Uuid,
    pub child_id: Uuid,
    pub relationship_kind: ChildRelationshipKind,
    pub birth_order: Option<i16>,
}

/// Privacy-stripped social/family edge for circle shares (notes & how_we_met omitted).
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PublicNetworkEdge {
    pub id: String,
    pub source: Uuid,
    pub target: Uuid,
    pub category: NetworkEdgeCategory,
    pub relation_type: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PublicShareResponse {
    pub title: String,
    pub scope: ShareScope,
    pub root_person_id: Option<Uuid>,
    pub circle_name: Option<String>,
    pub circle_color: Option<String>,
    pub allow_contributions: bool,
    pub people: Vec<PublicPerson>,
    pub unions: Vec<PublicUnion>,
    pub union_children: Vec<PublicUnionChild>,
    pub edges: Vec<PublicNetworkEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct ShareContributionRecord {
    pub id: Uuid,
    pub share_link_id: Uuid,
    pub contributor_name: String,
    pub target_person_id: Option<Uuid>,
    pub relation: Option<String>,
    pub proposed_first_name: Option<String>,
    pub proposed_last_name: Option<String>,
    pub proposed_birth_date: Option<NaiveDate>,
    pub proposed_death_date: Option<NaiveDate>,
    pub note: String,
    pub status: ContributionStatus,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct SubmitContributionRequest {
    pub contributor_name: String,
    pub target_person_id: Option<Uuid>,
    /// Optional quick-family relation (`parent`, `partner`, `child`, `sibling`) when proposing a new relative.
    pub relation: Option<String>,
    pub proposed_first_name: Option<String>,
    pub proposed_last_name: Option<String>,
    pub proposed_birth_date: Option<NaiveDate>,
    pub proposed_death_date: Option<NaiveDate>,
    pub note: String,
}
