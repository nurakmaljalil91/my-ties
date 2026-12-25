use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::models::{people::PersonSummary, serde_helpers::double_option};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct LifeEventRecord {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub title: String,
    pub event_type: String,
    pub event_date: Option<NaiveDate>,
    pub location: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct LifeEventParticipantRecord {
    pub event_id: Uuid,
    pub person_id: Uuid,
    pub role: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LifeEventParticipantSummary {
    pub person: PersonSummary,
    pub role: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LifeEventWithParticipants {
    pub id: Uuid,
    pub title: String,
    pub event_type: String,
    pub event_date: Option<NaiveDate>,
    pub location: Option<String>,
    pub notes: Option<String>,
    pub participants: Vec<LifeEventParticipantSummary>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct LifeEventParticipantInput {
    pub person_id: Uuid,
    pub role: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateLifeEventRequest {
    pub title: String,
    pub event_type: Option<String>,
    pub event_date: Option<NaiveDate>,
    pub location: Option<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub participants: Vec<LifeEventParticipantInput>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct UpdateLifeEventRequest {
    pub title: Option<String>,
    pub event_type: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<NaiveDate>, nullable = true)]
    pub event_date: Option<Option<NaiveDate>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>, nullable = true)]
    pub location: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>, nullable = true)]
    pub notes: Option<Option<String>>,
    pub participants: Option<Vec<LifeEventParticipantInput>>,
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
pub struct ListLifeEventsQuery {
    pub person_id: Option<Uuid>,
}
