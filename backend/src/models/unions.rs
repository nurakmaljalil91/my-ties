use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::models::serde_helpers::double_option;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema,
)]
#[sqlx(type_name = "union_type", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum UnionType {
    #[default]
    Marriage,
    Engaged,
    Partnership,
    Divorced,
    Separated,
    Widowed,
    SingleParent,
    Other,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema,
)]
#[sqlx(type_name = "child_relationship_kind", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ChildRelationshipKind {
    #[default]
    Biological,
    Adopted,
    Step,
    Foster,
    Guardian,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct UnionRecord {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub partner_a_id: Uuid,
    pub partner_b_id: Option<Uuid>,
    pub union_type: UnionType,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct UnionChildRecord {
    pub union_id: Uuid,
    pub child_id: Uuid,
    pub relationship_kind: ChildRelationshipKind,
    pub birth_order: Option<i16>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateUnionRequest {
    pub partner_a_id: Uuid,
    pub partner_b_id: Option<Uuid>,
    pub union_type: Option<UnionType>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct UpdateUnionRequest {
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<Uuid>, nullable = true)]
    pub partner_b_id: Option<Option<Uuid>>,
    pub union_type: Option<UnionType>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<NaiveDate>, nullable = true)]
    pub start_date: Option<Option<NaiveDate>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<NaiveDate>, nullable = true)]
    pub end_date: Option<Option<NaiveDate>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>, nullable = true)]
    pub notes: Option<Option<String>>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct AddUnionChildRequest {
    pub child_id: Uuid,
    pub relationship_kind: Option<ChildRelationshipKind>,
    pub birth_order: Option<i16>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct UpdateUnionChildRequest {
    pub relationship_kind: Option<ChildRelationshipKind>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<i16>, nullable = true)]
    pub birth_order: Option<Option<i16>>,
}
