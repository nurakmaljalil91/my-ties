use chrono::NaiveDate;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use crate::{
    error::AppResult,
    models::events::{LifeEventParticipantRecord, LifeEventRecord},
};

const EVENT_COLUMNS: &str = r#"
    id, owner_id, title, event_type, event_date, location, notes, created_at, updated_at
"#;

pub async fn list_events(
    pool: &PgPool,
    owner_id: Uuid,
    person_id: Option<Uuid>,
) -> AppResult<Vec<LifeEventRecord>> {
    let query = format!(
        r#"
        SELECT {EVENT_COLUMNS}
        FROM life_events le
        WHERE le.owner_id = $1
          AND (
              $2::uuid IS NULL
              OR EXISTS (
                  SELECT 1 FROM life_event_participants lep
                  WHERE lep.event_id = le.id AND lep.person_id = $2
              )
          )
        ORDER BY le.event_date DESC NULLS LAST, le.created_at DESC, le.id DESC
        "#
    );

    let rows = sqlx::query_as::<_, LifeEventRecord>(&query)
        .bind(owner_id)
        .bind(person_id)
        .fetch_all(pool)
        .await?;

    Ok(rows)
}

pub async fn get_event(
    pool: &PgPool,
    owner_id: Uuid,
    event_id: Uuid,
) -> AppResult<Option<LifeEventRecord>> {
    let query = format!(
        r#"
        SELECT {EVENT_COLUMNS}
        FROM life_events
        WHERE owner_id = $1 AND id = $2
        "#
    );

    let row = sqlx::query_as::<_, LifeEventRecord>(&query)
        .bind(owner_id)
        .bind(event_id)
        .fetch_optional(pool)
        .await?;

    Ok(row)
}

pub async fn list_participants_for_events(
    pool: &PgPool,
    owner_id: Uuid,
    event_ids: &[Uuid],
) -> AppResult<Vec<LifeEventParticipantRecord>> {
    if event_ids.is_empty() {
        return Ok(Vec::new());
    }

    let rows = sqlx::query_as::<_, LifeEventParticipantRecord>(
        r#"
        SELECT lep.event_id, lep.person_id, lep.role
        FROM life_event_participants lep
        JOIN life_events le ON le.id = lep.event_id
        WHERE le.owner_id = $1 AND lep.event_id = ANY($2)
        ORDER BY lep.event_id ASC, lep.person_id ASC
        "#,
    )
    .bind(owner_id)
    .bind(event_ids)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn list_all_event_participants(
    pool: &PgPool,
    owner_id: Uuid,
) -> AppResult<Vec<LifeEventParticipantRecord>> {
    let rows = sqlx::query_as::<_, LifeEventParticipantRecord>(
        r#"
        SELECT lep.event_id, lep.person_id, lep.role
        FROM life_event_participants lep
        JOIN life_events le ON le.id = lep.event_id
        WHERE le.owner_id = $1
        ORDER BY lep.event_id ASC, lep.person_id ASC
        "#,
    )
    .bind(owner_id)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_event<'e, E>(
    executor: E,
    id: Uuid,
    owner_id: Uuid,
    title: &str,
    event_type: &str,
    event_date: Option<NaiveDate>,
    location: Option<&str>,
    notes: Option<&str>,
) -> AppResult<LifeEventRecord>
where
    E: PgExecutor<'e>,
{
    let query = format!(
        r#"
        INSERT INTO life_events (id, owner_id, title, event_type, event_date, location, notes)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING {EVENT_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, LifeEventRecord>(&query)
        .bind(id)
        .bind(owner_id)
        .bind(title)
        .bind(event_type)
        .bind(event_date)
        .bind(location)
        .bind(notes)
        .fetch_one(executor)
        .await?;

    Ok(row)
}

#[allow(clippy::too_many_arguments)]
pub async fn update_event<'e, E>(
    executor: E,
    owner_id: Uuid,
    event_id: Uuid,
    title: &str,
    event_type: &str,
    event_date: Option<NaiveDate>,
    location: Option<&str>,
    notes: Option<&str>,
) -> AppResult<Option<LifeEventRecord>>
where
    E: PgExecutor<'e>,
{
    let query = format!(
        r#"
        UPDATE life_events
        SET title = $3, event_type = $4, event_date = $5, location = $6, notes = $7
        WHERE owner_id = $1 AND id = $2
        RETURNING {EVENT_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, LifeEventRecord>(&query)
        .bind(owner_id)
        .bind(event_id)
        .bind(title)
        .bind(event_type)
        .bind(event_date)
        .bind(location)
        .bind(notes)
        .fetch_optional(executor)
        .await?;

    Ok(row)
}

pub async fn insert_event_participant<'e, E>(
    executor: E,
    event_id: Uuid,
    person_id: Uuid,
    role: Option<&str>,
) -> AppResult<()>
where
    E: PgExecutor<'e>,
{
    sqlx::query(
        r#"
        INSERT INTO life_event_participants (event_id, person_id, role)
        VALUES ($1, $2, $3)
        ON CONFLICT (event_id, person_id)
        DO UPDATE SET role = EXCLUDED.role
        "#,
    )
    .bind(event_id)
    .bind(person_id)
    .bind(role)
    .execute(executor)
    .await?;

    Ok(())
}

pub async fn clear_event_participants<'e, E>(executor: E, event_id: Uuid) -> AppResult<()>
where
    E: PgExecutor<'e>,
{
    sqlx::query("DELETE FROM life_event_participants WHERE event_id = $1")
        .bind(event_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn delete_event(pool: &PgPool, owner_id: Uuid, event_id: Uuid) -> AppResult<bool> {
    let res = sqlx::query("DELETE FROM life_events WHERE owner_id = $1 AND id = $2")
        .bind(owner_id)
        .bind(event_id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}
