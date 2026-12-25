use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::models::{
    circles::CircleMembershipSummary,
    relationships::SocialRelationType,
    serde_helpers::double_option,
    unions::{ChildRelationshipKind, UnionChildRecord, UnionRecord, UnionType},
};

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema,
)]
#[sqlx(type_name = "date_precision", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum DatePrecision {
    Exact,
    Month,
    Year,
    Approximate,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
pub struct ContactInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub social: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Person {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub first_name: String,
    pub last_name: Option<String>,
    pub nickname: Option<String>,
    pub gender: Option<String>,
    pub birth_date: Option<NaiveDate>,
    pub birth_date_precision: DatePrecision,
    pub death_date: Option<NaiveDate>,
    pub death_date_precision: DatePrecision,
    pub is_living: bool,
    pub is_self: bool,
    pub avatar_url: Option<String>,
    pub location: Option<String>,
    pub occupation: Option<String>,
    pub bio: Option<String>,
    pub contact_info: ContactInfo,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreatePersonRequest {
    pub first_name: String,
    pub last_name: Option<String>,
    pub nickname: Option<String>,
    pub gender: Option<String>,
    pub birth_date: Option<NaiveDate>,
    pub birth_date_precision: Option<DatePrecision>,
    pub death_date: Option<NaiveDate>,
    pub death_date_precision: Option<DatePrecision>,
    pub is_living: Option<bool>,
    pub avatar_url: Option<String>,
    pub location: Option<String>,
    pub occupation: Option<String>,
    pub bio: Option<String>,
    pub contact_info: Option<ContactInfo>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct UpdatePersonRequest {
    pub first_name: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>, nullable = true)]
    pub last_name: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>, nullable = true)]
    pub nickname: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>, nullable = true)]
    pub gender: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<NaiveDate>, nullable = true)]
    pub birth_date: Option<Option<NaiveDate>>,
    pub birth_date_precision: Option<DatePrecision>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<NaiveDate>, nullable = true)]
    pub death_date: Option<Option<NaiveDate>>,
    pub death_date_precision: Option<DatePrecision>,
    pub is_living: Option<bool>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>, nullable = true)]
    pub avatar_url: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>, nullable = true)]
    pub location: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>, nullable = true)]
    pub occupation: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>, nullable = true)]
    pub bio: Option<Option<String>>,
    pub contact_info: Option<ContactInfo>,
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
pub struct ListPeopleQuery {
    pub q: Option<String>,
    pub circle_id: Option<Uuid>,
    pub is_living: Option<bool>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PaginatedPeopleResponse {
    pub items: Vec<Person>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PersonSummary {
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
    pub is_self: bool,
    pub avatar_url: Option<String>,
}

impl From<&Person> for PersonSummary {
    fn from(p: &Person) -> Self {
        Self {
            id: p.id,
            first_name: p.first_name.clone(),
            last_name: p.last_name.clone(),
            nickname: p.nickname.clone(),
            gender: p.gender.clone(),
            birth_date: p.birth_date,
            birth_date_precision: p.birth_date_precision,
            death_date: p.death_date,
            death_date_precision: p.death_date_precision,
            is_living: p.is_living,
            is_self: p.is_self,
            avatar_url: p.avatar_url.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FamilyLinkSummary {
    pub union_id: Uuid,
    pub union_type: UnionType,
    pub relationship_kind: Option<ChildRelationshipKind>,
    pub person: PersonSummary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipDirection {
    Undirected,
    Outgoing,
    Incoming,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SocialLinkSummary {
    pub id: Uuid,
    pub relation_type: SocialRelationType,
    pub custom_label: Option<String>,
    pub is_directed: bool,
    pub direction: RelationshipDirection,
    pub closeness: Option<i16>,
    pub how_we_met: Option<String>,
    pub since_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub notes: Option<String>,
    pub person: PersonSummary,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PersonDetailResponse {
    pub person: Person,
    pub parents: Vec<FamilyLinkSummary>,
    pub partners: Vec<FamilyLinkSummary>,
    pub children: Vec<FamilyLinkSummary>,
    pub siblings: Vec<PersonSummary>,
    pub unions: Vec<UnionRecord>,
    pub relationships: Vec<SocialLinkSummary>,
    pub circles: Vec<CircleMembershipSummary>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum QuickFamilyRelation {
    Parent,
    Partner,
    Child,
    Sibling,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct QuickFamilyRequest {
    pub relation: QuickFamilyRelation,
    /// Link an existing person instead of creating a new one.
    pub existing_person_id: Option<Uuid>,
    /// Create a new person and attach them in one transaction.
    pub person: Option<CreatePersonRequest>,
    /// Optional target union when adding a child (useful when a person has multiple unions).
    pub union_id: Option<Uuid>,
    pub union_type: Option<UnionType>,
    pub relationship_kind: Option<ChildRelationshipKind>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct QuickFamilyResponse {
    pub person: Person,
    pub union: UnionRecord,
    pub child_link: Option<UnionChildRecord>,
}
