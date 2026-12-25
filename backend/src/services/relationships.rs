use chrono::NaiveDate;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    db::{people as people_db, relationships as rel_db},
    error::{AppError, AppResult},
    models::relationships::{
        CreateRelationshipRequest, ListRelationshipsQuery, RelationshipRecord, SocialRelationType,
        UpdateRelationshipRequest,
    },
    services::graph_invariants::canonical_undirected_pair,
};

pub async fn list_relationships(
    pool: &PgPool,
    owner_id: Uuid,
    query: ListRelationshipsQuery,
) -> AppResult<Vec<RelationshipRecord>> {
    if let Some(closeness) = query.min_closeness {
        validate_closeness(closeness)?;
    }
    rel_db::list_relationships(
        pool,
        owner_id,
        query.person_id,
        query.relation_type,
        query.min_closeness,
    )
    .await
}

pub async fn create_relationship(
    pool: &PgPool,
    owner_id: Uuid,
    req: CreateRelationshipRequest,
) -> AppResult<RelationshipRecord> {
    if people_db::get_person(pool, owner_id, req.person_a_id)
        .await?
        .is_none()
    {
        return Err(AppError::NotFound("Person A not found.".to_string()));
    }
    if people_db::get_person(pool, owner_id, req.person_b_id)
        .await?
        .is_none()
    {
        return Err(AppError::NotFound("Person B not found.".to_string()));
    }

    let relation_type = req.relation_type.unwrap_or_default();
    // Enforce undirected for romantic dating / ex_partner ties per domain invariants
    let is_directed = if relation_type.is_romantic() {
        false
    } else {
        req.is_directed
            .unwrap_or_else(|| relation_type.default_is_directed())
    };

    let (person_a_id, person_b_id) =
        normalize_relationship_pair(req.person_a_id, req.person_b_id, is_directed)?;

    let custom_label = validate_custom_label(relation_type, req.custom_label)?;
    if let Some(c) = req.closeness {
        validate_closeness(c)?;
    }
    validate_date_range(req.since_date, req.end_date)?;

    rel_db::insert_relationship(
        pool,
        Uuid::now_v7(),
        owner_id,
        person_a_id,
        person_b_id,
        relation_type,
        custom_label.as_deref(),
        is_directed,
        req.closeness,
        trim_opt(req.how_we_met).as_deref(),
        req.since_date,
        req.end_date,
        trim_opt(req.notes).as_deref(),
    )
    .await
}

pub async fn update_relationship(
    pool: &PgPool,
    owner_id: Uuid,
    relationship_id: Uuid,
    req: UpdateRelationshipRequest,
) -> AppResult<RelationshipRecord> {
    let existing = rel_db::get_relationship(pool, owner_id, relationship_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Relationship not found.".to_string()))?;

    let relation_type = req.relation_type.unwrap_or(existing.relation_type);
    let is_directed = if relation_type.is_romantic() {
        false
    } else {
        req.is_directed.unwrap_or(existing.is_directed)
    };

    let (person_a_id, person_b_id) =
        normalize_relationship_pair(existing.person_a_id, existing.person_b_id, is_directed)?;

    let custom_label_input = match req.custom_label {
        Some(v) => v,
        None => existing.custom_label,
    };
    let custom_label = validate_custom_label(relation_type, custom_label_input)?;

    let closeness = match req.closeness {
        Some(c) => c,
        None => existing.closeness,
    };
    if let Some(c) = closeness {
        validate_closeness(c)?;
    }

    let since_date = req.since_date.unwrap_or(existing.since_date);
    let end_date = req.end_date.unwrap_or(existing.end_date);
    validate_date_range(since_date, end_date)?;

    let how_we_met = match req.how_we_met {
        Some(v) => trim_opt(v),
        None => existing.how_we_met,
    };
    let notes = match req.notes {
        Some(v) => trim_opt(v),
        None => existing.notes,
    };

    rel_db::update_relationship(
        pool,
        owner_id,
        relationship_id,
        person_a_id,
        person_b_id,
        relation_type,
        custom_label.as_deref(),
        is_directed,
        closeness,
        how_we_met.as_deref(),
        since_date,
        end_date,
        notes.as_deref(),
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Relationship not found.".to_string()))
}

pub async fn delete_relationship(
    pool: &PgPool,
    owner_id: Uuid,
    relationship_id: Uuid,
) -> AppResult<()> {
    let deleted = rel_db::delete_relationship(pool, owner_id, relationship_id).await?;
    if !deleted {
        return Err(AppError::NotFound("Relationship not found.".to_string()));
    }
    Ok(())
}

pub fn normalize_relationship_pair(a: Uuid, b: Uuid, is_directed: bool) -> AppResult<(Uuid, Uuid)> {
    if a == b {
        return Err(AppError::validation_field(
            "person_b_id",
            "A person cannot be linked to themselves.",
        ));
    }
    if is_directed {
        Ok((a, b))
    } else {
        canonical_undirected_pair(a, b)
    }
}

pub fn validate_closeness(closeness: i16) -> AppResult<()> {
    if !(1..=5).contains(&closeness) {
        return Err(AppError::validation_field(
            "closeness",
            "Closeness must be between 1 and 5.",
        ));
    }
    Ok(())
}

pub fn validate_custom_label(
    relation_type: SocialRelationType,
    custom_label: Option<String>,
) -> AppResult<Option<String>> {
    let trimmed = trim_opt(custom_label);
    if relation_type == SocialRelationType::Custom && trimmed.is_none() {
        return Err(AppError::validation_field(
            "custom_label",
            "Custom label is required when relation_type is 'custom'.",
        ));
    }
    Ok(trimmed)
}

pub fn validate_date_range(
    since_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
) -> AppResult<()> {
    if let (Some(s), Some(e)) = (since_date, end_date) {
        if e < s {
            return Err(AppError::validation_field(
                "end_date",
                "End date cannot be earlier than since date.",
            ));
        }
    }
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_canonical_ordering_for_undirected_and_preserves_directed() {
        let a = Uuid::from_u128(10);
        let b = Uuid::from_u128(20);

        assert_eq!(normalize_relationship_pair(b, a, false).unwrap(), (a, b));
        assert_eq!(normalize_relationship_pair(b, a, true).unwrap(), (b, a));
        assert!(normalize_relationship_pair(a, a, false).is_err());
    }

    #[test]
    fn validates_closeness_custom_label_and_dates() {
        assert!(validate_closeness(1).is_ok());
        assert!(validate_closeness(5).is_ok());
        assert!(validate_closeness(0).is_err());
        assert!(validate_closeness(6).is_err());

        assert!(validate_custom_label(SocialRelationType::Custom, None).is_err());
        assert!(validate_custom_label(SocialRelationType::Custom, Some("  ".into())).is_err());
        assert_eq!(
            validate_custom_label(SocialRelationType::Custom, Some("Gym buddy".into())).unwrap(),
            Some("Gym buddy".to_string())
        );

        let d1 = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let d2 = NaiveDate::from_ymd_opt(2024, 6, 1).unwrap();
        assert!(validate_date_range(Some(d1), Some(d2)).is_ok());
        assert!(validate_date_range(Some(d2), Some(d1)).is_err());
    }
}
