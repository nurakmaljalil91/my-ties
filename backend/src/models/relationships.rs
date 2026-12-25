use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::models::serde_helpers::double_option;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema,
)]
#[sqlx(type_name = "social_relation_type", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum SocialRelationType {
    Dating,
    ExPartner,
    #[default]
    Friend,
    CloseFriend,
    BestFriend,
    Colleague,
    Classmate,
    Mentor,
    Neighbor,
    Acquaintance,
    IntroducedBy,
    Custom,
}

impl SocialRelationType {
    pub fn default_is_directed(self) -> bool {
        matches!(self, Self::Mentor | Self::IntroducedBy)
    }

    pub fn is_romantic(self) -> bool {
        matches!(self, Self::Dating | Self::ExPartner)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct RelationshipRecord {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub person_a_id: Uuid,
    pub person_b_id: Uuid,
    pub relation_type: SocialRelationType,
    pub custom_label: Option<String>,
    pub is_directed: bool,
    pub closeness: Option<i16>,
    pub how_we_met: Option<String>,
    pub since_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
pub struct ListRelationshipsQuery {
    pub person_id: Option<Uuid>,
    pub relation_type: Option<SocialRelationType>,
    pub min_closeness: Option<i16>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateRelationshipRequest {
    pub person_a_id: Uuid,
    pub person_b_id: Uuid,
    pub relation_type: Option<SocialRelationType>,
    pub custom_label: Option<String>,
    pub is_directed: Option<bool>,
    pub closeness: Option<i16>,
    pub how_we_met: Option<String>,
    pub since_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct UpdateRelationshipRequest {
    pub relation_type: Option<SocialRelationType>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>, nullable = true)]
    pub custom_label: Option<Option<String>>,
    pub is_directed: Option<bool>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<i16>, nullable = true)]
    pub closeness: Option<Option<i16>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>, nullable = true)]
    pub how_we_met: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<NaiveDate>, nullable = true)]
    pub since_date: Option<Option<NaiveDate>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<NaiveDate>, nullable = true)]
    pub end_date: Option<Option<NaiveDate>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>, nullable = true)]
    pub notes: Option<Option<String>>,
}
