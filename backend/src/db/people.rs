use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{types::Json, FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use crate::{
    error::AppResult,
    models::people::{ContactInfo, DatePrecision, Person},
};

#[derive(Debug, Clone, FromRow)]
struct PersonRow {
    id: Uuid,
    owner_id: Uuid,
    first_name: String,
    last_name: Option<String>,
    nickname: Option<String>,
    gender: Option<String>,
    birth_date: Option<NaiveDate>,
    birth_date_precision: DatePrecision,
    death_date: Option<NaiveDate>,
    death_date_precision: DatePrecision,
    is_living: bool,
    is_self: bool,
    avatar_url: Option<String>,
    location: Option<String>,
    occupation: Option<String>,
    bio: Option<String>,
    contact_info: Json<ContactInfo>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<PersonRow> for Person {
    fn from(row: PersonRow) -> Self {
        Self {
            id: row.id,
            owner_id: row.owner_id,
            first_name: row.first_name,
            last_name: row.last_name,
            nickname: row.nickname,
            gender: row.gender,
            birth_date: row.birth_date,
            birth_date_precision: row.birth_date_precision,
            death_date: row.death_date,
            death_date_precision: row.death_date_precision,
            is_living: row.is_living,
            is_self: row.is_self,
            avatar_url: row.avatar_url,
            location: row.location,
            occupation: row.occupation,
            bio: row.bio,
            contact_info: row.contact_info.0,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub struct NewPersonParams {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub first_name: String,
    pub last_name: Option<String>,
    pub nickname: Option<String>,
    pub gender: Option<String>,
    pub birth_date: Option<NaiveDate>,
    pub birth_date_precision: DatePrecision,
    pub death_date: Option<NaiveDate>,
    pub death_date_precision: DatePrecision,
    pub is_living: bool,
    pub avatar_url: Option<String>,
    pub location: Option<String>,
    pub occupation: Option<String>,
    pub bio: Option<String>,
    pub contact_info: ContactInfo,
}

const PERSON_COLUMNS: &str = r#"
    id, owner_id, first_name, last_name, nickname, gender,
    birth_date, birth_date_precision, death_date, death_date_precision,
    is_living, is_self, avatar_url, location, occupation, bio,
    contact_info, created_at, updated_at
"#;

pub async fn list_people(
    pool: &PgPool,
    owner_id: Uuid,
    search: Option<&str>,
    circle_id: Option<Uuid>,
    is_living: Option<bool>,
    limit: i64,
    offset: i64,
) -> AppResult<(Vec<Person>, i64)> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));

    let total = sqlx::query_scalar::<_, i64>(
        r#"
        SELECT COUNT(*)
        FROM people p
        WHERE p.owner_id = $1
          AND ($2::boolean IS NULL OR p.is_living = $2)
          AND (
              $3::uuid IS NULL
              OR EXISTS (
                  SELECT 1 FROM person_circles pc
                  WHERE pc.person_id = p.id AND pc.circle_id = $3
              )
          )
          AND (
              $4::text IS NULL
              OR lower(p.first_name) LIKE $4
              OR lower(coalesce(p.last_name, '')) LIKE $4
              OR lower(coalesce(p.nickname, '')) LIKE $4
              OR lower(p.first_name || ' ' || coalesce(p.last_name, '')) LIKE $4
              OR lower(coalesce(p.location, '')) LIKE $4
              OR lower(coalesce(p.occupation, '')) LIKE $4
          )
        "#,
    )
    .bind(owner_id)
    .bind(is_living)
    .bind(circle_id)
    .bind(&search_pattern)
    .fetch_one(pool)
    .await?;

    let query = format!(
        r#"
        SELECT {PERSON_COLUMNS}
        FROM people p
        WHERE p.owner_id = $1
          AND ($2::boolean IS NULL OR p.is_living = $2)
          AND (
              $3::uuid IS NULL
              OR EXISTS (
                  SELECT 1 FROM person_circles pc
                  WHERE pc.person_id = p.id AND pc.circle_id = $3
              )
          )
          AND (
              $4::text IS NULL
              OR lower(p.first_name) LIKE $4
              OR lower(coalesce(p.last_name, '')) LIKE $4
              OR lower(coalesce(p.nickname, '')) LIKE $4
              OR lower(p.first_name || ' ' || coalesce(p.last_name, '')) LIKE $4
              OR lower(coalesce(p.location, '')) LIKE $4
              OR lower(coalesce(p.occupation, '')) LIKE $4
          )
        ORDER BY p.is_self DESC, lower(p.first_name) ASC, lower(coalesce(p.last_name, '')) ASC, p.id ASC
        LIMIT $5 OFFSET $6
        "#
    );

    let rows = sqlx::query_as::<_, PersonRow>(&query)
        .bind(owner_id)
        .bind(is_living)
        .bind(circle_id)
        .bind(&search_pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    Ok((rows.into_iter().map(Person::from).collect(), total))
}

pub async fn list_all_people(pool: &PgPool, owner_id: Uuid) -> AppResult<Vec<Person>> {
    let query = format!(
        r#"
        SELECT {PERSON_COLUMNS}
        FROM people
        WHERE owner_id = $1
        ORDER BY is_self DESC, lower(first_name) ASC, lower(coalesce(last_name, '')) ASC, id ASC
        "#
    );

    let rows = sqlx::query_as::<_, PersonRow>(&query)
        .bind(owner_id)
        .fetch_all(pool)
        .await?;

    Ok(rows.into_iter().map(Person::from).collect())
}

pub async fn get_person<'e, E>(
    executor: E,
    owner_id: Uuid,
    person_id: Uuid,
) -> AppResult<Option<Person>>
where
    E: PgExecutor<'e>,
{
    let query = format!(
        r#"
        SELECT {PERSON_COLUMNS}
        FROM people
        WHERE owner_id = $1 AND id = $2
        "#
    );

    let row = sqlx::query_as::<_, PersonRow>(&query)
        .bind(owner_id)
        .bind(person_id)
        .fetch_optional(executor)
        .await?;

    Ok(row.map(Person::from))
}

pub async fn list_people_by_ids(
    pool: &PgPool,
    owner_id: Uuid,
    ids: &[Uuid],
) -> AppResult<Vec<Person>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let query = format!(
        r#"
        SELECT {PERSON_COLUMNS}
        FROM people
        WHERE owner_id = $1 AND id = ANY($2)
        ORDER BY lower(first_name) ASC, lower(coalesce(last_name, '')) ASC, id ASC
        "#
    );

    let rows = sqlx::query_as::<_, PersonRow>(&query)
        .bind(owner_id)
        .bind(ids)
        .fetch_all(pool)
        .await?;

    Ok(rows.into_iter().map(Person::from).collect())
}

pub async fn find_first_person_id(pool: &PgPool, owner_id: Uuid) -> AppResult<Option<Uuid>> {
    let id = sqlx::query_scalar::<_, Uuid>(
        r#"
        SELECT id
        FROM people
        WHERE owner_id = $1
        ORDER BY is_self DESC, created_at ASC
        LIMIT 1
        "#,
    )
    .bind(owner_id)
    .fetch_optional(pool)
    .await?;

    Ok(id)
}

pub async fn insert_person<'e, E>(executor: E, params: NewPersonParams) -> AppResult<Person>
where
    E: PgExecutor<'e>,
{
    let query = format!(
        r#"
        INSERT INTO people (
            id, owner_id, first_name, last_name, nickname, gender,
            birth_date, birth_date_precision, death_date, death_date_precision,
            is_living, is_self, avatar_url, location, occupation, bio, contact_info
        )
        VALUES (
            $1, $2, $3, $4, $5, $6,
            $7, $8, $9, $10,
            $11, FALSE, $12, $13, $14, $15, $16
        )
        RETURNING {PERSON_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, PersonRow>(&query)
        .bind(params.id)
        .bind(params.owner_id)
        .bind(params.first_name)
        .bind(params.last_name)
        .bind(params.nickname)
        .bind(params.gender)
        .bind(params.birth_date)
        .bind(params.birth_date_precision)
        .bind(params.death_date)
        .bind(params.death_date_precision)
        .bind(params.is_living)
        .bind(params.avatar_url)
        .bind(params.location)
        .bind(params.occupation)
        .bind(params.bio)
        .bind(Json(params.contact_info))
        .fetch_one(executor)
        .await?;

    Ok(Person::from(row))
}

pub async fn update_person(pool: &PgPool, person: &Person) -> AppResult<Option<Person>> {
    let query = format!(
        r#"
        UPDATE people
        SET
            first_name = $3,
            last_name = $4,
            nickname = $5,
            gender = $6,
            birth_date = $7,
            birth_date_precision = $8,
            death_date = $9,
            death_date_precision = $10,
            is_living = $11,
            avatar_url = $12,
            location = $13,
            occupation = $14,
            bio = $15,
            contact_info = $16
        WHERE owner_id = $1 AND id = $2
        RETURNING {PERSON_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, PersonRow>(&query)
        .bind(person.owner_id)
        .bind(person.id)
        .bind(&person.first_name)
        .bind(&person.last_name)
        .bind(&person.nickname)
        .bind(&person.gender)
        .bind(person.birth_date)
        .bind(person.birth_date_precision)
        .bind(person.death_date)
        .bind(person.death_date_precision)
        .bind(person.is_living)
        .bind(&person.avatar_url)
        .bind(&person.location)
        .bind(&person.occupation)
        .bind(&person.bio)
        .bind(Json(&person.contact_info))
        .fetch_optional(pool)
        .await?;

    Ok(row.map(Person::from))
}

pub async fn set_avatar_url(
    pool: &PgPool,
    owner_id: Uuid,
    person_id: Uuid,
    avatar_url: Option<&str>,
) -> AppResult<Option<Person>> {
    let query = format!(
        r#"
        UPDATE people
        SET avatar_url = $3
        WHERE owner_id = $1 AND id = $2
        RETURNING {PERSON_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, PersonRow>(&query)
        .bind(owner_id)
        .bind(person_id)
        .bind(avatar_url)
        .fetch_optional(pool)
        .await?;

    Ok(row.map(Person::from))
}

pub async fn delete_person(pool: &PgPool, owner_id: Uuid, person_id: Uuid) -> AppResult<bool> {
    let result = sqlx::query(
        r#"
        DELETE FROM people
        WHERE owner_id = $1 AND id = $2
        "#,
    )
    .bind(owner_id)
    .bind(person_id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}
