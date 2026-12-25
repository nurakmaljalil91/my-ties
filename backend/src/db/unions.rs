use chrono::NaiveDate;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::unions::{ChildRelationshipKind, UnionChildRecord, UnionRecord, UnionType},
};

const UNION_COLUMNS: &str = r#"
    id, owner_id, partner_a_id, partner_b_id, union_type,
    start_date, end_date, notes, created_at, updated_at
"#;

pub async fn list_unions(pool: &PgPool, owner_id: Uuid) -> AppResult<Vec<UnionRecord>> {
    let query = format!(
        r#"
        SELECT {UNION_COLUMNS}
        FROM unions
        WHERE owner_id = $1
        ORDER BY created_at ASC, id ASC
        "#
    );

    let rows = sqlx::query_as::<_, UnionRecord>(&query)
        .bind(owner_id)
        .fetch_all(pool)
        .await?;

    Ok(rows)
}

pub async fn get_union<'e, E>(
    executor: E,
    owner_id: Uuid,
    union_id: Uuid,
) -> AppResult<Option<UnionRecord>>
where
    E: PgExecutor<'e>,
{
    let query = format!(
        r#"
        SELECT {UNION_COLUMNS}
        FROM unions
        WHERE owner_id = $1 AND id = $2
        "#
    );

    let row = sqlx::query_as::<_, UnionRecord>(&query)
        .bind(owner_id)
        .bind(union_id)
        .fetch_optional(executor)
        .await?;

    Ok(row)
}

pub async fn list_unions_for_person<'e, E>(
    executor: E,
    owner_id: Uuid,
    person_id: Uuid,
) -> AppResult<Vec<UnionRecord>>
where
    E: PgExecutor<'e>,
{
    let query = format!(
        r#"
        SELECT {UNION_COLUMNS}
        FROM unions
        WHERE owner_id = $1 AND (partner_a_id = $2 OR partner_b_id = $2)
        ORDER BY created_at ASC, id ASC
        "#
    );

    let rows = sqlx::query_as::<_, UnionRecord>(&query)
        .bind(owner_id)
        .bind(person_id)
        .fetch_all(executor)
        .await?;

    Ok(rows)
}

pub async fn list_parent_unions_for_child<'e, E>(
    executor: E,
    owner_id: Uuid,
    child_id: Uuid,
) -> AppResult<Vec<(UnionRecord, UnionChildRecord)>>
where
    E: PgExecutor<'e>,
{
    let unions = sqlx::query_as::<_, UnionRecord>(
        r#"
        SELECT u.id, u.owner_id, u.partner_a_id, u.partner_b_id, u.union_type,
               u.start_date, u.end_date, u.notes, u.created_at, u.updated_at
        FROM unions u
        JOIN union_children uc ON uc.union_id = u.id
        WHERE u.owner_id = $1 AND uc.child_id = $2
        ORDER BY u.created_at ASC, u.id ASC
        "#,
    )
    .bind(owner_id)
    .bind(child_id)
    .fetch_all(executor)
    .await?;

    Ok(unions
        .into_iter()
        .map(|u| {
            let dummy = UnionChildRecord {
                union_id: u.id,
                child_id,
                relationship_kind: ChildRelationshipKind::Biological,
                birth_order: None,
                created_at: u.created_at,
            };
            (u, dummy)
        })
        .collect())
}

pub async fn list_child_links_for_child(
    pool: &PgPool,
    owner_id: Uuid,
    child_id: Uuid,
) -> AppResult<Vec<UnionChildRecord>> {
    let rows = sqlx::query_as::<_, UnionChildRecord>(
        r#"
        SELECT uc.union_id, uc.child_id, uc.relationship_kind, uc.birth_order, uc.created_at
        FROM union_children uc
        JOIN unions u ON u.id = uc.union_id
        WHERE u.owner_id = $1 AND uc.child_id = $2
        ORDER BY uc.birth_order ASC NULLS LAST, uc.created_at ASC
        "#,
    )
    .bind(owner_id)
    .bind(child_id)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn list_children_for_unions(
    pool: &PgPool,
    owner_id: Uuid,
    union_ids: &[Uuid],
) -> AppResult<Vec<UnionChildRecord>> {
    if union_ids.is_empty() {
        return Ok(Vec::new());
    }

    let rows = sqlx::query_as::<_, UnionChildRecord>(
        r#"
        SELECT uc.union_id, uc.child_id, uc.relationship_kind, uc.birth_order, uc.created_at
        FROM union_children uc
        JOIN unions u ON u.id = uc.union_id
        WHERE u.owner_id = $1 AND uc.union_id = ANY($2)
        ORDER BY uc.birth_order ASC NULLS LAST, uc.created_at ASC, uc.child_id ASC
        "#,
    )
    .bind(owner_id)
    .bind(union_ids)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_union<'e, E>(
    executor: E,
    id: Uuid,
    owner_id: Uuid,
    partner_a_id: Uuid,
    partner_b_id: Option<Uuid>,
    union_type: UnionType,
    start_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
    notes: Option<&str>,
) -> AppResult<UnionRecord>
where
    E: PgExecutor<'e>,
{
    let query = format!(
        r#"
        INSERT INTO unions (id, owner_id, partner_a_id, partner_b_id, union_type, start_date, end_date, notes)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING {UNION_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, UnionRecord>(&query)
        .bind(id)
        .bind(owner_id)
        .bind(partner_a_id)
        .bind(partner_b_id)
        .bind(union_type)
        .bind(start_date)
        .bind(end_date)
        .bind(notes)
        .fetch_one(executor)
        .await?;

    Ok(row)
}

#[allow(clippy::too_many_arguments)]
pub async fn update_union<'e, E>(
    executor: E,
    owner_id: Uuid,
    union_id: Uuid,
    partner_a_id: Uuid,
    partner_b_id: Option<Uuid>,
    union_type: UnionType,
    start_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
    notes: Option<&str>,
) -> AppResult<Option<UnionRecord>>
where
    E: PgExecutor<'e>,
{
    let query = format!(
        r#"
        UPDATE unions
        SET
            partner_a_id = $3,
            partner_b_id = $4,
            union_type = $5,
            start_date = $6,
            end_date = $7,
            notes = $8
        WHERE owner_id = $1 AND id = $2
        RETURNING {UNION_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, UnionRecord>(&query)
        .bind(owner_id)
        .bind(union_id)
        .bind(partner_a_id)
        .bind(partner_b_id)
        .bind(union_type)
        .bind(start_date)
        .bind(end_date)
        .bind(notes)
        .fetch_optional(executor)
        .await?;

    Ok(row)
}

pub async fn delete_union(pool: &PgPool, owner_id: Uuid, union_id: Uuid) -> AppResult<bool> {
    let result = sqlx::query(
        r#"
        DELETE FROM unions
        WHERE owner_id = $1 AND id = $2
        "#,
    )
    .bind(owner_id)
    .bind(union_id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn insert_union_child<'e, E>(
    executor: E,
    union_id: Uuid,
    child_id: Uuid,
    relationship_kind: ChildRelationshipKind,
    birth_order: Option<i16>,
) -> AppResult<UnionChildRecord>
where
    E: PgExecutor<'e>,
{
    let row = sqlx::query_as::<_, UnionChildRecord>(
        r#"
        INSERT INTO union_children (union_id, child_id, relationship_kind, birth_order)
        VALUES ($1, $2, $3, $4)
        RETURNING union_id, child_id, relationship_kind, birth_order, created_at
        "#,
    )
    .bind(union_id)
    .bind(child_id)
    .bind(relationship_kind)
    .bind(birth_order)
    .fetch_one(executor)
    .await
    .map_err(|err| {
        if let sqlx::Error::Database(ref db_err) = err {
            if db_err.code().as_deref() == Some("23505") {
                return AppError::Conflict("This person is already a child of this union.".into());
            }
        }
        AppError::Database(err)
    })?;

    Ok(row)
}

pub async fn update_union_child(
    pool: &PgPool,
    owner_id: Uuid,
    union_id: Uuid,
    child_id: Uuid,
    relationship_kind: ChildRelationshipKind,
    birth_order: Option<i16>,
) -> AppResult<Option<UnionChildRecord>> {
    let row = sqlx::query_as::<_, UnionChildRecord>(
        r#"
        UPDATE union_children uc
        SET relationship_kind = $4, birth_order = $5
        FROM unions u
        WHERE u.id = uc.union_id
          AND u.owner_id = $1
          AND uc.union_id = $2
          AND uc.child_id = $3
        RETURNING uc.union_id, uc.child_id, uc.relationship_kind, uc.birth_order, uc.created_at
        "#,
    )
    .bind(owner_id)
    .bind(union_id)
    .bind(child_id)
    .bind(relationship_kind)
    .bind(birth_order)
    .fetch_optional(pool)
    .await?;

    Ok(row)
}

pub async fn delete_union_child(
    pool: &PgPool,
    owner_id: Uuid,
    union_id: Uuid,
    child_id: Uuid,
) -> AppResult<bool> {
    let result = sqlx::query(
        r#"
        DELETE FROM union_children uc
        USING unions u
        WHERE u.id = uc.union_id
          AND u.owner_id = $1
          AND uc.union_id = $2
          AND uc.child_id = $3
        "#,
    )
    .bind(owner_id)
    .bind(union_id)
    .bind(child_id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

/// Checks if `candidate_ancestor` is already an ancestor of any UUID in `targets`
/// within the owner's family graph. Used to reject parent-child cycles.
pub async fn is_ancestor_of_any<'e, E>(
    executor: E,
    owner_id: Uuid,
    candidate_ancestor: Uuid,
    targets: &[Uuid],
) -> AppResult<bool>
where
    E: PgExecutor<'e>,
{
    if targets.is_empty() {
        return Ok(false);
    }

    let found = sqlx::query_scalar::<_, bool>(
        r#"
        WITH RECURSIVE descendants(person_id, visited) AS (
            SELECT $2::uuid, ARRAY[$2::uuid]
            UNION ALL
            SELECT uc.child_id, d.visited || uc.child_id
            FROM descendants d
            JOIN unions u
              ON u.owner_id = $1
             AND (u.partner_a_id = d.person_id OR u.partner_b_id = d.person_id)
            JOIN union_children uc ON uc.union_id = u.id
            WHERE NOT (uc.child_id = ANY(d.visited))
        )
        SELECT EXISTS(SELECT 1 FROM descendants WHERE person_id = ANY($3::uuid[]))
        "#,
    )
    .bind(owner_id)
    .bind(candidate_ancestor)
    .bind(targets)
    .fetch_one(executor)
    .await?;

    Ok(found)
}
