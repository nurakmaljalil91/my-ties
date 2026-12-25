use std::collections::HashSet;

use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    db::{circles as circles_db, people as people_db},
    error::{AppError, AppResult},
    models::circles::{
        AddCircleMembersRequest, CircleWithCount, CreateCircleRequest, PersonCircleLink,
        UpdateCircleRequest,
    },
};

const DEFAULT_CIRCLE_COLOR: &str = "#6366f1";

pub async fn list_circles(pool: &PgPool, owner_id: Uuid) -> AppResult<Vec<CircleWithCount>> {
    circles_db::list_circles(pool, owner_id).await
}

pub async fn create_circle(
    pool: &PgPool,
    owner_id: Uuid,
    req: CreateCircleRequest,
) -> AppResult<CircleWithCount> {
    let name = req.name.trim();
    if name.is_empty() {
        return Err(AppError::validation_field(
            "name",
            "Circle name is required.",
        ));
    }

    let color = normalize_color(req.color.as_deref().unwrap_or(DEFAULT_CIRCLE_COLOR))?;

    circles_db::insert_circle(
        pool,
        Uuid::now_v7(),
        owner_id,
        name,
        trim_opt(req.description).as_deref(),
        &color,
        trim_opt(req.icon).as_deref(),
    )
    .await
}

pub async fn update_circle(
    pool: &PgPool,
    owner_id: Uuid,
    circle_id: Uuid,
    req: UpdateCircleRequest,
) -> AppResult<CircleWithCount> {
    let existing = circles_db::get_circle(pool, owner_id, circle_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Circle not found.".to_string()))?;

    let name = match req.name {
        Some(n) => {
            let trimmed = n.trim().to_string();
            if trimmed.is_empty() {
                return Err(AppError::validation_field(
                    "name",
                    "Circle name cannot be empty.",
                ));
            }
            trimmed
        }
        None => existing.name,
    };

    let color = match req.color {
        Some(c) => normalize_color(&c)?,
        None => existing.color,
    };

    let description = match req.description {
        Some(d) => trim_opt(d),
        None => existing.description,
    };

    let icon = match req.icon {
        Some(i) => trim_opt(i),
        None => existing.icon,
    };

    circles_db::update_circle(
        pool,
        owner_id,
        circle_id,
        &name,
        description.as_deref(),
        &color,
        icon.as_deref(),
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Circle not found.".to_string()))
}

pub async fn delete_circle(pool: &PgPool, owner_id: Uuid, circle_id: Uuid) -> AppResult<()> {
    let deleted = circles_db::delete_circle(pool, owner_id, circle_id).await?;
    if !deleted {
        return Err(AppError::NotFound("Circle not found.".to_string()));
    }
    Ok(())
}

pub async fn add_members(
    pool: &PgPool,
    owner_id: Uuid,
    circle_id: Uuid,
    req: AddCircleMembersRequest,
) -> AppResult<Vec<PersonCircleLink>> {
    if circles_db::get_circle(pool, owner_id, circle_id)
        .await?
        .is_none()
    {
        return Err(AppError::NotFound("Circle not found.".to_string()));
    }

    let unique_ids: Vec<Uuid> = req
        .person_ids
        .into_iter()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if unique_ids.is_empty() {
        return Err(AppError::validation_field(
            "person_ids",
            "Provide at least one person ID.",
        ));
    }

    let owned_people = people_db::list_people_by_ids(pool, owner_id, &unique_ids).await?;
    if owned_people.len() != unique_ids.len() {
        return Err(AppError::NotFound(
            "One or more people were not found.".to_string(),
        ));
    }

    circles_db::add_members(
        pool,
        circle_id,
        &unique_ids,
        trim_opt(req.role).as_deref(),
        req.joined_at,
    )
    .await
}

pub async fn remove_member(
    pool: &PgPool,
    owner_id: Uuid,
    circle_id: Uuid,
    person_id: Uuid,
) -> AppResult<()> {
    let removed = circles_db::remove_member(pool, owner_id, circle_id, person_id).await?;
    if !removed {
        return Err(AppError::NotFound(
            "Circle membership not found.".to_string(),
        ));
    }
    Ok(())
}

fn normalize_color(raw: &str) -> AppResult<String> {
    let c = raw.trim();
    let valid_hex = c.starts_with('#')
        && (c.len() == 4 || c.len() == 7)
        && c[1..].chars().all(|ch| ch.is_ascii_hexdigit());
    if !valid_hex {
        return Err(AppError::validation_field(
            "color",
            "Color must be a valid hex code like #6366f1.",
        ));
    }
    Ok(c.to_lowercase())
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
