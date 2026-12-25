use std::collections::{HashMap, HashSet};

use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    db::{events as events_db, people as people_db},
    error::{AppError, AppResult},
    models::{
        events::{
            CreateLifeEventRequest, LifeEventParticipantInput, LifeEventParticipantSummary,
            LifeEventRecord, LifeEventWithParticipants, ListLifeEventsQuery,
            UpdateLifeEventRequest,
        },
        people::PersonSummary,
    },
};

pub async fn list_events(
    pool: &PgPool,
    owner_id: Uuid,
    query: ListLifeEventsQuery,
) -> AppResult<Vec<LifeEventWithParticipants>> {
    let events = events_db::list_events(pool, owner_id, query.person_id).await?;
    hydrate_events(pool, owner_id, events).await
}

pub async fn create_event(
    pool: &PgPool,
    owner_id: Uuid,
    req: CreateLifeEventRequest,
) -> AppResult<LifeEventWithParticipants> {
    let title = req.title.trim();
    if title.is_empty() {
        return Err(AppError::validation_field(
            "title",
            "Event title is required.",
        ));
    }

    let event_type = req
        .event_type
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("milestone");

    validate_owned_participants(pool, owner_id, &req.participants).await?;

    let mut tx = pool.begin().await?;
    let event = events_db::insert_event(
        &mut *tx,
        Uuid::now_v7(),
        owner_id,
        title,
        event_type,
        req.event_date,
        trim_opt(req.location).as_deref(),
        trim_opt(req.notes).as_deref(),
    )
    .await?;

    for p in &req.participants {
        events_db::insert_event_participant(
            &mut *tx,
            event.id,
            p.person_id,
            trim_opt(p.role.clone()).as_deref(),
        )
        .await?;
    }

    tx.commit().await?;

    let mut hydrated = hydrate_events(pool, owner_id, vec![event]).await?;
    hydrated
        .pop()
        .ok_or_else(|| AppError::Internal("Failed to load created event.".to_string()))
}

pub async fn update_event(
    pool: &PgPool,
    owner_id: Uuid,
    event_id: Uuid,
    req: UpdateLifeEventRequest,
) -> AppResult<LifeEventWithParticipants> {
    let existing = events_db::get_event(pool, owner_id, event_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Life event not found.".to_string()))?;

    let title = match req.title {
        Some(t) => {
            let trimmed = t.trim().to_string();
            if trimmed.is_empty() {
                return Err(AppError::validation_field(
                    "title",
                    "Event title cannot be empty.",
                ));
            }
            trimmed
        }
        None => existing.title,
    };

    let event_type = match req.event_type {
        Some(et) => {
            let trimmed = et.trim().to_string();
            if trimmed.is_empty() {
                "milestone".to_string()
            } else {
                trimmed
            }
        }
        None => existing.event_type,
    };

    let event_date = req.event_date.unwrap_or(existing.event_date);
    let location = match req.location {
        Some(l) => trim_opt(l),
        None => existing.location,
    };
    let notes = match req.notes {
        Some(n) => trim_opt(n),
        None => existing.notes,
    };

    if let Some(ref participants) = req.participants {
        validate_owned_participants(pool, owner_id, participants).await?;
    }

    let mut tx = pool.begin().await?;
    let updated = events_db::update_event(
        &mut *tx,
        owner_id,
        event_id,
        &title,
        &event_type,
        event_date,
        location.as_deref(),
        notes.as_deref(),
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Life event not found.".to_string()))?;

    if let Some(participants) = req.participants {
        events_db::clear_event_participants(&mut *tx, event_id).await?;
        for p in participants {
            events_db::insert_event_participant(
                &mut *tx,
                event_id,
                p.person_id,
                trim_opt(p.role).as_deref(),
            )
            .await?;
        }
    }

    tx.commit().await?;

    let mut hydrated = hydrate_events(pool, owner_id, vec![updated]).await?;
    hydrated
        .pop()
        .ok_or_else(|| AppError::NotFound("Life event not found.".to_string()))
}

pub async fn delete_event(pool: &PgPool, owner_id: Uuid, event_id: Uuid) -> AppResult<()> {
    let deleted = events_db::delete_event(pool, owner_id, event_id).await?;
    if !deleted {
        return Err(AppError::NotFound("Life event not found.".to_string()));
    }
    Ok(())
}

async fn validate_owned_participants(
    pool: &PgPool,
    owner_id: Uuid,
    participants: &[LifeEventParticipantInput],
) -> AppResult<()> {
    let unique_ids: Vec<Uuid> = participants
        .iter()
        .map(|p| p.person_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if unique_ids.is_empty() {
        return Ok(());
    }
    let found = people_db::list_people_by_ids(pool, owner_id, &unique_ids).await?;
    if found.len() != unique_ids.len() {
        return Err(AppError::NotFound(
            "One or more event participants were not found.".to_string(),
        ));
    }
    Ok(())
}

async fn hydrate_events(
    pool: &PgPool,
    owner_id: Uuid,
    events: Vec<LifeEventRecord>,
) -> AppResult<Vec<LifeEventWithParticipants>> {
    if events.is_empty() {
        return Ok(Vec::new());
    }

    let event_ids: Vec<Uuid> = events.iter().map(|e| e.id).collect();
    let participants = events_db::list_participants_for_events(pool, owner_id, &event_ids).await?;

    let person_ids: Vec<Uuid> = participants
        .iter()
        .map(|p| p.person_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let people = people_db::list_people_by_ids(pool, owner_id, &person_ids).await?;
    let people_map: HashMap<Uuid, PersonSummary> = people
        .iter()
        .map(|p| (p.id, PersonSummary::from(p)))
        .collect();

    let mut by_event: HashMap<Uuid, Vec<LifeEventParticipantSummary>> = HashMap::new();
    for part in participants {
        if let Some(person) = people_map.get(&part.person_id) {
            by_event
                .entry(part.event_id)
                .or_default()
                .push(LifeEventParticipantSummary {
                    person: person.clone(),
                    role: part.role,
                });
        }
    }

    Ok(events
        .into_iter()
        .map(|e| {
            let parts = by_event.remove(&e.id).unwrap_or_default();
            LifeEventWithParticipants {
                id: e.id,
                title: e.title,
                event_type: e.event_type,
                event_date: e.event_date,
                location: e.location,
                notes: e.notes,
                participants: parts,
                created_at: e.created_at,
                updated_at: e.updated_at,
            }
        })
        .collect())
}

fn trim_opt(value: Option<String>) -> Option<String> {
    value.and_then(|s| {
        let t = s.trim().to_string();
        if t.is_empty() {
            None
        } else {
            Some(t)
        }
    })
}
