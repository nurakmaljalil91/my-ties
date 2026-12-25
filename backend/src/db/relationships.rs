use chrono::NaiveDate;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::relationships::{RelationshipRecord, SocialRelationType},
};

const REL_COLUMNS: &str = r#"
    id, owner_id, person_a_id, person_b_id, relation_type, custom_label,
    is_directed, closeness, how_we_met, since_date, end_date, notes,
    created_at, updated_at
"#;

pub async fn list_relationships(
    pool: &PgPool,
    owner_id: Uuid,
    person_id: Option<Uuid>,
    relation_type: Option<SocialRelationType>,
    min_closeness: Option<i16>,
) -> AppResult<Vec<RelationshipRecord>> {
    let query = format!(
        r#"
        SELECT {REL_COLUMNS}
        FROM relationships
        WHERE owner_id = $1
          AND ($2::uuid IS NULL OR person_a_id = $2 OR person_b_id = $2)
          AND ($3::social_relation_type IS NULL OR relation_type = $3)
          AND ($4::smallint IS NULL OR coalesce(closeness, 0) >= $4)
        ORDER BY created_at DESC, id DESC
        "#
    );

    let rows = sqlx::query_as::<_, RelationshipRecord>(&query)
        .bind(owner_id)
        .bind(person_id)
        .bind(relation_type)
        .bind(min_closeness)
        .fetch_all(pool)
        .await?;

    Ok(rows)
}

pub async fn get_relationship(
    pool: &PgPool,
    owner_id: Uuid,
    relationship_id: Uuid,
) -> AppResult<Option<RelationshipRecord>> {
    let query = format!(
        r#"
        SELECT {REL_COLUMNS}
        FROM relationships
        WHERE owner_id = $1 AND id = $2
        "#
    );

    let row = sqlx::query_as::<_, RelationshipRecord>(&query)
        .bind(owner_id)
        .bind(relationship_id)
        .fetch_optional(pool)
        .await?;

    Ok(row)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_relationship<'e, E>(
    executor: E,
    id: Uuid,
    owner_id: Uuid,
    person_a_id: Uuid,
    person_b_id: Uuid,
    relation_type: SocialRelationType,
    custom_label: Option<&str>,
    is_directed: bool,
    closeness: Option<i16>,
    how_we_met: Option<&str>,
    since_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
    notes: Option<&str>,
) -> AppResult<RelationshipRecord>
where
    E: PgExecutor<'e>,
{
    let query = format!(
        r#"
        INSERT INTO relationships (
            id, owner_id, person_a_id, person_b_id, relation_type, custom_label,
            is_directed, closeness, how_we_met, since_date, end_date, notes
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        RETURNING {REL_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, RelationshipRecord>(&query)
        .bind(id)
        .bind(owner_id)
        .bind(person_a_id)
        .bind(person_b_id)
        .bind(relation_type)
        .bind(custom_label)
        .bind(is_directed)
        .bind(closeness)
        .bind(how_we_met)
        .bind(since_date)
        .bind(end_date)
        .bind(notes)
        .fetch_one(executor)
        .await
        .map_err(map_relationship_write_error)?;

    Ok(row)
}

#[allow(clippy::too_many_arguments)]
pub async fn update_relationship(
    pool: &PgPool,
    owner_id: Uuid,
    relationship_id: Uuid,
    person_a_id: Uuid,
    person_b_id: Uuid,
    relation_type: SocialRelationType,
    custom_label: Option<&str>,
    is_directed: bool,
    closeness: Option<i16>,
    how_we_met: Option<&str>,
    since_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
    notes: Option<&str>,
) -> AppResult<Option<RelationshipRecord>> {
    let query = format!(
        r#"
        UPDATE relationships
        SET
            person_a_id = $3,
            person_b_id = $4,
            relation_type = $5,
            custom_label = $6,
            is_directed = $7,
            closeness = $8,
            how_we_met = $9,
            since_date = $10,
            end_date = $11,
            notes = $12
        WHERE owner_id = $1 AND id = $2
        RETURNING {REL_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, RelationshipRecord>(&query)
        .bind(owner_id)
        .bind(relationship_id)
        .bind(person_a_id)
        .bind(person_b_id)
        .bind(relation_type)
        .bind(custom_label)
        .bind(is_directed)
        .bind(closeness)
        .bind(how_we_met)
        .bind(since_date)
        .bind(end_date)
        .bind(notes)
        .fetch_optional(pool)
        .await
        .map_err(map_relationship_write_error)?;

    Ok(row)
}

pub async fn delete_relationship(
    pool: &PgPool,
    owner_id: Uuid,
    relationship_id: Uuid,
) -> AppResult<bool> {
    let result = sqlx::query(
        r#"
        DELETE FROM relationships
        WHERE owner_id = $1 AND id = $2
        "#,
    )
    .bind(owner_id)
    .bind(relationship_id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

fn map_relationship_write_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err {
        if db_err.code().as_deref() == Some("23505") {
            return AppError::Conflict(
                "A relationship of this type already exists between these two people.".to_string(),
            );
        }
    }
    AppError::Database(err)
}
