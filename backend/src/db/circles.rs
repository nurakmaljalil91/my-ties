use chrono::NaiveDate;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::circles::{CircleMembershipSummary, CircleWithCount, PersonCircleLink},
};

pub async fn list_circles(pool: &PgPool, owner_id: Uuid) -> AppResult<Vec<CircleWithCount>> {
    let rows = sqlx::query_as::<_, CircleWithCount>(
        r#"
        SELECT
            c.id,
            c.owner_id,
            c.name,
            c.description,
            c.color,
            c.icon,
            COUNT(pc.person_id) AS member_count,
            c.created_at,
            c.updated_at
        FROM circles c
        LEFT JOIN person_circles pc ON pc.circle_id = c.id
        WHERE c.owner_id = $1
        GROUP BY c.id
        ORDER BY lower(c.name) ASC, c.id ASC
        "#,
    )
    .bind(owner_id)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn get_circle(
    pool: &PgPool,
    owner_id: Uuid,
    circle_id: Uuid,
) -> AppResult<Option<CircleWithCount>> {
    let row = sqlx::query_as::<_, CircleWithCount>(
        r#"
        SELECT
            c.id,
            c.owner_id,
            c.name,
            c.description,
            c.color,
            c.icon,
            COUNT(pc.person_id) AS member_count,
            c.created_at,
            c.updated_at
        FROM circles c
        LEFT JOIN person_circles pc ON pc.circle_id = c.id
        WHERE c.owner_id = $1 AND c.id = $2
        GROUP BY c.id
        "#,
    )
    .bind(owner_id)
    .bind(circle_id)
    .fetch_optional(pool)
    .await?;

    Ok(row)
}

pub async fn insert_circle<'e, E>(
    executor: E,
    id: Uuid,
    owner_id: Uuid,
    name: &str,
    description: Option<&str>,
    color: &str,
    icon: Option<&str>,
) -> AppResult<CircleWithCount>
where
    E: PgExecutor<'e>,
{
    let row = sqlx::query_as::<_, CircleWithCount>(
        r#"
        INSERT INTO circles (id, owner_id, name, description, color, icon)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING
            id, owner_id, name, description, color, icon,
            0::bigint AS member_count,
            created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(owner_id)
    .bind(name)
    .bind(description)
    .bind(color)
    .bind(icon)
    .fetch_one(executor)
    .await
    .map_err(map_circle_write_error)?;

    Ok(row)
}

pub async fn update_circle(
    pool: &PgPool,
    owner_id: Uuid,
    circle_id: Uuid,
    name: &str,
    description: Option<&str>,
    color: &str,
    icon: Option<&str>,
) -> AppResult<Option<CircleWithCount>> {
    let updated_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        UPDATE circles
        SET name = $3, description = $4, color = $5, icon = $6
        WHERE owner_id = $1 AND id = $2
        RETURNING id
        "#,
    )
    .bind(owner_id)
    .bind(circle_id)
    .bind(name)
    .bind(description)
    .bind(color)
    .bind(icon)
    .fetch_optional(pool)
    .await
    .map_err(map_circle_write_error)?;

    match updated_id {
        Some(id) => get_circle(pool, owner_id, id).await,
        None => Ok(None),
    }
}

pub async fn delete_circle(pool: &PgPool, owner_id: Uuid, circle_id: Uuid) -> AppResult<bool> {
    let result = sqlx::query(
        r#"
        DELETE FROM circles
        WHERE owner_id = $1 AND id = $2
        "#,
    )
    .bind(owner_id)
    .bind(circle_id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn add_members(
    pool: &PgPool,
    circle_id: Uuid,
    person_ids: &[Uuid],
    role: Option<&str>,
    joined_at: Option<NaiveDate>,
) -> AppResult<Vec<PersonCircleLink>> {
    if person_ids.is_empty() {
        return Ok(Vec::new());
    }

    let mut tx = pool.begin().await?;
    let mut links = Vec::with_capacity(person_ids.len());

    for &person_id in person_ids {
        let link = sqlx::query_as::<_, PersonCircleLink>(
            r#"
            INSERT INTO person_circles (person_id, circle_id, role, joined_at)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (person_id, circle_id)
            DO UPDATE SET
                role = COALESCE(EXCLUDED.role, person_circles.role),
                joined_at = COALESCE(EXCLUDED.joined_at, person_circles.joined_at)
            RETURNING person_id, circle_id, role, joined_at
            "#,
        )
        .bind(person_id)
        .bind(circle_id)
        .bind(role)
        .bind(joined_at)
        .fetch_one(&mut *tx)
        .await?;
        links.push(link);
    }

    tx.commit().await?;
    Ok(links)
}

pub async fn remove_member(
    pool: &PgPool,
    owner_id: Uuid,
    circle_id: Uuid,
    person_id: Uuid,
) -> AppResult<bool> {
    let result = sqlx::query(
        r#"
        DELETE FROM person_circles pc
        USING circles c
        WHERE c.id = pc.circle_id
          AND c.owner_id = $1
          AND pc.circle_id = $2
          AND pc.person_id = $3
        "#,
    )
    .bind(owner_id)
    .bind(circle_id)
    .bind(person_id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn list_circles_for_person(
    pool: &PgPool,
    owner_id: Uuid,
    person_id: Uuid,
) -> AppResult<Vec<CircleMembershipSummary>> {
    let rows = sqlx::query_as::<_, CircleMembershipSummary>(
        r#"
        SELECT c.id, c.name, c.color, c.icon, pc.role
        FROM circles c
        JOIN person_circles pc ON pc.circle_id = c.id
        WHERE c.owner_id = $1 AND pc.person_id = $2
        ORDER BY lower(c.name) ASC, c.id ASC
        "#,
    )
    .bind(owner_id)
    .bind(person_id)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn list_all_memberships(pool: &PgPool, owner_id: Uuid) -> AppResult<Vec<(Uuid, Uuid)>> {
    let rows = sqlx::query_as::<_, (Uuid, Uuid)>(
        r#"
        SELECT pc.person_id, pc.circle_id
        FROM person_circles pc
        JOIN circles c ON c.id = pc.circle_id
        WHERE c.owner_id = $1
        "#,
    )
    .bind(owner_id)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn list_all_person_circles(
    pool: &PgPool,
    owner_id: Uuid,
) -> AppResult<Vec<PersonCircleLink>> {
    let rows = sqlx::query_as::<_, PersonCircleLink>(
        r#"
        SELECT pc.person_id, pc.circle_id, pc.role, pc.joined_at
        FROM person_circles pc
        JOIN circles c ON c.id = pc.circle_id
        WHERE c.owner_id = $1
        "#,
    )
    .bind(owner_id)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn insert_person_circle<'e, E>(
    executor: E,
    person_id: Uuid,
    circle_id: Uuid,
    role: Option<&str>,
    joined_at: Option<NaiveDate>,
) -> AppResult<()>
where
    E: PgExecutor<'e>,
{
    sqlx::query(
        r#"
        INSERT INTO person_circles (person_id, circle_id, role, joined_at)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (person_id, circle_id) DO NOTHING
        "#,
    )
    .bind(person_id)
    .bind(circle_id)
    .bind(role)
    .bind(joined_at)
    .execute(executor)
    .await?;

    Ok(())
}

fn map_circle_write_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err {
        if db_err.code().as_deref() == Some("23505") {
            return AppError::Conflict("A circle with that name already exists.".to_string());
        }
    }
    AppError::Database(err)
}
