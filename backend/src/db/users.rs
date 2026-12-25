use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub display_name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct UserWithSelfPerson {
    pub user: UserRow,
    pub self_person_id: Option<Uuid>,
}

pub async fn create_user_with_self_person(
    pool: &PgPool,
    email: &str,
    password_hash: &str,
    display_name: &str,
    first_name: &str,
    last_name: Option<&str>,
) -> AppResult<UserWithSelfPerson> {
    let mut tx = pool.begin().await?;

    let user_id = Uuid::now_v7();
    let user = sqlx::query_as::<_, UserRow>(
        r#"
        INSERT INTO users (id, email, password_hash, display_name)
        VALUES ($1, $2, $3, $4)
        RETURNING id, email, password_hash, display_name, created_at, updated_at
        "#,
    )
    .bind(user_id)
    .bind(email)
    .bind(password_hash)
    .bind(display_name)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_user_insert_error)?;

    let self_person_id = Uuid::now_v7();
    sqlx::query(
        r#"
        INSERT INTO people (id, owner_id, first_name, last_name, is_living, is_self)
        VALUES ($1, $2, $3, $4, TRUE, TRUE)
        "#,
    )
    .bind(self_person_id)
    .bind(user.id)
    .bind(first_name)
    .bind(last_name)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(UserWithSelfPerson {
        user,
        self_person_id: Some(self_person_id),
    })
}

pub async fn find_user_by_email(pool: &PgPool, email: &str) -> AppResult<Option<UserRow>> {
    let user = sqlx::query_as::<_, UserRow>(
        r#"
        SELECT id, email, password_hash, display_name, created_at, updated_at
        FROM users
        WHERE email = $1
        "#,
    )
    .bind(email)
    .fetch_optional(pool)
    .await?;

    Ok(user)
}

pub async fn find_user_with_self_by_id(
    pool: &PgPool,
    user_id: Uuid,
) -> AppResult<Option<UserWithSelfPerson>> {
    let user = sqlx::query_as::<_, UserRow>(
        r#"
        SELECT id, email, password_hash, display_name, created_at, updated_at
        FROM users
        WHERE id = $1
        "#,
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    let Some(user) = user else {
        return Ok(None);
    };

    let self_person_id = find_self_person_id(pool, user.id).await?;

    Ok(Some(UserWithSelfPerson {
        user,
        self_person_id,
    }))
}

pub async fn find_self_person_id(pool: &PgPool, owner_id: Uuid) -> AppResult<Option<Uuid>> {
    let id = sqlx::query_scalar::<_, Uuid>(
        r#"
        SELECT id
        FROM people
        WHERE owner_id = $1 AND is_self = TRUE
        LIMIT 1
        "#,
    )
    .bind(owner_id)
    .fetch_optional(pool)
    .await?;

    Ok(id)
}

fn map_user_insert_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err {
        if db_err.code().as_deref() == Some("23505") {
            return AppError::Conflict("An account with that email already exists.".to_string());
        }
    }
    AppError::Database(err)
}
