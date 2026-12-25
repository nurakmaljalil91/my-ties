use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    error::AppResult,
    models::shares::{
        ContributionStatus, ShareContributionRecord, ShareLinkRecord, ShareLinkWithCounts,
        ShareScope,
    },
};

#[derive(Debug, FromRow)]
struct ShareLinkWithCountRow {
    id: Uuid,
    token: String,
    title: String,
    scope: ShareScope,
    root_person_id: Option<Uuid>,
    circle_id: Option<Uuid>,
    up_depth: i16,
    down_depth: i16,
    include_dates: bool,
    allow_contributions: bool,
    expires_at: Option<DateTime<Utc>>,
    revoked_at: Option<DateTime<Utc>>,
    pending_contributions: i64,
    created_at: DateTime<Utc>,
}

impl From<ShareLinkWithCountRow> for ShareLinkWithCounts {
    fn from(r: ShareLinkWithCountRow) -> Self {
        Self {
            id: r.id,
            token: r.token,
            title: r.title,
            scope: r.scope,
            root_person_id: r.root_person_id,
            circle_id: r.circle_id,
            up_depth: r.up_depth,
            down_depth: r.down_depth,
            include_dates: r.include_dates,
            allow_contributions: r.allow_contributions,
            expires_at: r.expires_at,
            revoked_at: r.revoked_at,
            pending_contributions: r.pending_contributions,
            created_at: r.created_at,
        }
    }
}

pub async fn list_share_links(
    pool: &PgPool,
    owner_id: Uuid,
) -> AppResult<Vec<ShareLinkWithCounts>> {
    let rows = sqlx::query_as::<_, ShareLinkWithCountRow>(
        r#"
        SELECT
            s.id,
            s.token,
            s.title,
            s.scope,
            s.root_person_id,
            s.circle_id,
            s.up_depth,
            s.down_depth,
            s.include_dates,
            s.allow_contributions,
            s.expires_at,
            s.revoked_at,
            COUNT(sc.id) FILTER (WHERE sc.status = 'pending') AS pending_contributions,
            s.created_at
        FROM share_links s
        LEFT JOIN share_contributions sc ON sc.share_link_id = s.id
        WHERE s.owner_id = $1
          AND s.revoked_at IS NULL
        GROUP BY s.id
        ORDER BY s.created_at DESC
        "#,
    )
    .bind(owner_id)
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(ShareLinkWithCounts::from).collect())
}

pub async fn get_share_link_by_id(
    pool: &PgPool,
    owner_id: Uuid,
    share_id: Uuid,
) -> AppResult<Option<ShareLinkRecord>> {
    let row = sqlx::query_as::<_, ShareLinkRecord>(
        r#"
        SELECT
            id, owner_id, token, title, scope, root_person_id, circle_id,
            up_depth, down_depth, include_dates, allow_contributions,
            expires_at, revoked_at, created_at, updated_at
        FROM share_links
        WHERE owner_id = $1 AND id = $2
        "#,
    )
    .bind(owner_id)
    .bind(share_id)
    .fetch_optional(pool)
    .await?;

    Ok(row)
}

pub async fn get_active_share_link_by_token(
    pool: &PgPool,
    token: &str,
) -> AppResult<Option<ShareLinkRecord>> {
    let row = sqlx::query_as::<_, ShareLinkRecord>(
        r#"
        SELECT
            id, owner_id, token, title, scope, root_person_id, circle_id,
            up_depth, down_depth, include_dates, allow_contributions,
            expires_at, revoked_at, created_at, updated_at
        FROM share_links
        WHERE token = $1
          AND revoked_at IS NULL
          AND (expires_at IS NULL OR expires_at > now())
        "#,
    )
    .bind(token)
    .fetch_optional(pool)
    .await?;

    Ok(row)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_share_link(
    pool: &PgPool,
    id: Uuid,
    owner_id: Uuid,
    token: &str,
    title: &str,
    scope: ShareScope,
    root_person_id: Option<Uuid>,
    circle_id: Option<Uuid>,
    up_depth: i16,
    down_depth: i16,
    include_dates: bool,
    allow_contributions: bool,
    expires_at: Option<DateTime<Utc>>,
) -> AppResult<ShareLinkWithCounts> {
    let row = sqlx::query_as::<_, ShareLinkWithCountRow>(
        r#"
        INSERT INTO share_links (
            id, owner_id, token, title, scope, root_person_id, circle_id,
            up_depth, down_depth, include_dates, allow_contributions, expires_at
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        RETURNING
            id, token, title, scope, root_person_id, circle_id,
            up_depth, down_depth, include_dates, allow_contributions,
            expires_at, revoked_at, 0::bigint AS pending_contributions, created_at
        "#,
    )
    .bind(id)
    .bind(owner_id)
    .bind(token)
    .bind(title)
    .bind(scope)
    .bind(root_person_id)
    .bind(circle_id)
    .bind(up_depth)
    .bind(down_depth)
    .bind(include_dates)
    .bind(allow_contributions)
    .bind(expires_at)
    .fetch_one(pool)
    .await?;

    Ok(ShareLinkWithCounts::from(row))
}

pub async fn revoke_share_link(pool: &PgPool, owner_id: Uuid, share_id: Uuid) -> AppResult<bool> {
    let res = sqlx::query(
        r#"
        UPDATE share_links
        SET revoked_at = now()
        WHERE owner_id = $1 AND id = $2 AND revoked_at IS NULL
        "#,
    )
    .bind(owner_id)
    .bind(share_id)
    .execute(pool)
    .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn list_contributions(
    pool: &PgPool,
    owner_id: Uuid,
    share_id: Uuid,
) -> AppResult<Vec<ShareContributionRecord>> {
    let rows = sqlx::query_as::<_, ShareContributionRecord>(
        r#"
        SELECT
            id, share_link_id, contributor_name, target_person_id, relation,
            proposed_first_name, proposed_last_name, proposed_birth_date,
            proposed_death_date, note, status, created_at
        FROM share_contributions
        WHERE owner_id = $1 AND share_link_id = $2
        ORDER BY
            CASE WHEN status = 'pending' THEN 0 ELSE 1 END,
            created_at DESC
        "#,
    )
    .bind(owner_id)
    .bind(share_id)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn get_contribution(
    pool: &PgPool,
    owner_id: Uuid,
    share_id: Uuid,
    contrib_id: Uuid,
) -> AppResult<Option<ShareContributionRecord>> {
    let row = sqlx::query_as::<_, ShareContributionRecord>(
        r#"
        SELECT
            id, share_link_id, contributor_name, target_person_id, relation,
            proposed_first_name, proposed_last_name, proposed_birth_date,
            proposed_death_date, note, status, created_at
        FROM share_contributions
        WHERE owner_id = $1 AND share_link_id = $2 AND id = $3
        "#,
    )
    .bind(owner_id)
    .bind(share_id)
    .bind(contrib_id)
    .fetch_optional(pool)
    .await?;

    Ok(row)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_contribution(
    pool: &PgPool,
    id: Uuid,
    share_link_id: Uuid,
    owner_id: Uuid,
    contributor_name: &str,
    target_person_id: Option<Uuid>,
    relation: Option<&str>,
    proposed_first_name: Option<&str>,
    proposed_last_name: Option<&str>,
    proposed_birth_date: Option<NaiveDate>,
    proposed_death_date: Option<NaiveDate>,
    note: &str,
) -> AppResult<ShareContributionRecord> {
    let row = sqlx::query_as::<_, ShareContributionRecord>(
        r#"
        INSERT INTO share_contributions (
            id, share_link_id, owner_id, contributor_name, target_person_id,
            relation, proposed_first_name, proposed_last_name,
            proposed_birth_date, proposed_death_date, note
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        RETURNING
            id, share_link_id, contributor_name, target_person_id, relation,
            proposed_first_name, proposed_last_name, proposed_birth_date,
            proposed_death_date, note, status, created_at
        "#,
    )
    .bind(id)
    .bind(share_link_id)
    .bind(owner_id)
    .bind(contributor_name)
    .bind(target_person_id)
    .bind(relation)
    .bind(proposed_first_name)
    .bind(proposed_last_name)
    .bind(proposed_birth_date)
    .bind(proposed_death_date)
    .bind(note)
    .fetch_one(pool)
    .await?;

    Ok(row)
}

pub async fn update_contribution_status(
    pool: &PgPool,
    owner_id: Uuid,
    share_id: Uuid,
    contrib_id: Uuid,
    status: ContributionStatus,
) -> AppResult<Option<ShareContributionRecord>> {
    let row = sqlx::query_as::<_, ShareContributionRecord>(
        r#"
        UPDATE share_contributions
        SET status = $4
        WHERE owner_id = $1 AND share_link_id = $2 AND id = $3
        RETURNING
            id, share_link_id, contributor_name, target_person_id, relation,
            proposed_first_name, proposed_last_name, proposed_birth_date,
            proposed_death_date, note, status, created_at
        "#,
    )
    .bind(owner_id)
    .bind(share_id)
    .bind(contrib_id)
    .bind(status)
    .fetch_optional(pool)
    .await?;

    Ok(row)
}
