use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::models::{
    circles::{CircleWithCount, PersonCircleLink},
    events::{LifeEventParticipantRecord, LifeEventRecord},
    people::Person,
    relationships::RelationshipRecord,
    unions::{UnionChildRecord, UnionRecord},
};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ExportBundle {
    pub version: String,
    pub exported_at: DateTime<Utc>,
    #[serde(default)]
    pub people: Vec<Person>,
    #[serde(default)]
    pub unions: Vec<UnionRecord>,
    #[serde(default)]
    pub union_children: Vec<UnionChildRecord>,
    #[serde(default)]
    pub relationships: Vec<RelationshipRecord>,
    #[serde(default)]
    pub circles: Vec<CircleWithCount>,
    #[serde(default)]
    pub person_circles: Vec<PersonCircleLink>,
    #[serde(default)]
    pub life_events: Vec<LifeEventRecord>,
    #[serde(default)]
    pub life_event_participants: Vec<LifeEventParticipantRecord>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ImportGedcomRequest {
    pub gedcom: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
pub struct ImportSummary {
    pub people_imported: usize,
    pub unions_imported: usize,
    pub union_children_imported: usize,
    pub relationships_imported: usize,
    pub circles_imported: usize,
    pub events_imported: usize,
}
