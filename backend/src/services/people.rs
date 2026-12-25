use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    db::{
        circles as circles_db, people as people_db, relationships as rel_db, unions as unions_db,
    },
    error::{AppError, AppResult},
    models::{
        people::{
            CreatePersonRequest, DatePrecision, FamilyLinkSummary, ListPeopleQuery,
            PaginatedPeopleResponse, Person, PersonDetailResponse, PersonSummary,
            RelationshipDirection, SocialLinkSummary, UpdatePersonRequest,
        },
        unions::UnionRecord,
    },
};

const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 200;

pub async fn list_people(
    pool: &PgPool,
    owner_id: Uuid,
    query: ListPeopleQuery,
) -> AppResult<PaginatedPeopleResponse> {
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = query.offset.unwrap_or(0).max(0);

    let (items, total) = people_db::list_people(
        pool,
        owner_id,
        query.q.as_deref(),
        query.circle_id,
        query.is_living,
        limit,
        offset,
    )
    .await?;

    Ok(PaginatedPeopleResponse {
        items,
        total,
        limit,
        offset,
    })
}

pub async fn create_person(
    pool: &PgPool,
    owner_id: Uuid,
    req: CreatePersonRequest,
) -> AppResult<Person> {
    let params = build_new_person_params(owner_id, req)?;
    people_db::insert_person(pool, params).await
}

pub fn build_new_person_params(
    owner_id: Uuid,
    req: CreatePersonRequest,
) -> AppResult<people_db::NewPersonParams> {
    let first_name = req.first_name.trim().to_string();
    if first_name.is_empty() {
        return Err(AppError::validation_field(
            "first_name",
            "First name is required.",
        ));
    }

    let is_living = resolve_and_validate_dates(req.birth_date, req.death_date, req.is_living)?;
    let birth_date_precision = req
        .birth_date_precision
        .unwrap_or(if req.birth_date.is_some() {
            DatePrecision::Exact
        } else {
            DatePrecision::Unknown
        });
    let death_date_precision = req
        .death_date_precision
        .unwrap_or(if req.death_date.is_some() {
            DatePrecision::Exact
        } else {
            DatePrecision::Unknown
        });

    Ok(people_db::NewPersonParams {
        id: Uuid::now_v7(),
        owner_id,
        first_name,
        last_name: trim_opt(req.last_name),
        nickname: trim_opt(req.nickname),
        gender: trim_opt(req.gender),
        birth_date: req.birth_date,
        birth_date_precision,
        death_date: req.death_date,
        death_date_precision,
        is_living,
        avatar_url: trim_opt(req.avatar_url),
        location: trim_opt(req.location),
        occupation: trim_opt(req.occupation),
        bio: trim_opt(req.bio),
        contact_info: req.contact_info.unwrap_or_default(),
    })
}

pub async fn get_person_detail(
    pool: &PgPool,
    owner_id: Uuid,
    person_id: Uuid,
) -> AppResult<PersonDetailResponse> {
    let person = people_db::get_person(pool, owner_id, person_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Person not found.".to_string()))?;

    let own_unions = unions_db::list_unions_for_person(pool, owner_id, person_id).await?;
    let child_links_as_child =
        unions_db::list_child_links_for_child(pool, owner_id, person_id).await?;
    let parent_union_pairs =
        unions_db::list_parent_unions_for_child(pool, owner_id, person_id).await?;
    let parent_unions: Vec<UnionRecord> = parent_union_pairs.into_iter().map(|(u, _)| u).collect();

    let own_union_ids: Vec<Uuid> = own_unions.iter().map(|u| u.id).collect();
    let parent_union_ids: Vec<Uuid> = parent_unions.iter().map(|u| u.id).collect();

    let own_union_children =
        unions_db::list_children_for_unions(pool, owner_id, &own_union_ids).await?;
    let sibling_union_children =
        unions_db::list_children_for_unions(pool, owner_id, &parent_union_ids).await?;
    let rel_records =
        rel_db::list_relationships(pool, owner_id, Some(person_id), None, None).await?;
    let circles = circles_db::list_circles_for_person(pool, owner_id, person_id).await?;

    let mut related_ids: HashSet<Uuid> = HashSet::new();
    for u in &own_unions {
        if u.partner_a_id != person_id {
            related_ids.insert(u.partner_a_id);
        }
        if let Some(pb) = u.partner_b_id {
            if pb != person_id {
                related_ids.insert(pb);
            }
        }
    }
    for u in &parent_unions {
        related_ids.insert(u.partner_a_id);
        if let Some(pb) = u.partner_b_id {
            related_ids.insert(pb);
        }
    }
    for uc in &own_union_children {
        related_ids.insert(uc.child_id);
    }
    for uc in &sibling_union_children {
        if uc.child_id != person_id {
            related_ids.insert(uc.child_id);
        }
    }
    for rel in &rel_records {
        let other = if rel.person_a_id == person_id {
            rel.person_b_id
        } else {
            rel.person_a_id
        };
        related_ids.insert(other);
    }

    let id_vec: Vec<Uuid> = related_ids.into_iter().collect();
    let related_people = people_db::list_people_by_ids(pool, owner_id, &id_vec).await?;
    let people_map: HashMap<Uuid, PersonSummary> = related_people
        .iter()
        .map(|p| (p.id, PersonSummary::from(p)))
        .collect();

    let child_kind_by_union: HashMap<Uuid, _> = child_links_as_child
        .into_iter()
        .map(|cl| (cl.union_id, cl.relationship_kind))
        .collect();

    let mut parents = Vec::new();
    for u in &parent_unions {
        let kind = child_kind_by_union.get(&u.id).copied();
        if let Some(pa) = people_map.get(&u.partner_a_id) {
            parents.push(FamilyLinkSummary {
                union_id: u.id,
                union_type: u.union_type,
                relationship_kind: kind,
                person: pa.clone(),
            });
        }
        if let Some(pb_id) = u.partner_b_id {
            if let Some(pb) = people_map.get(&pb_id) {
                parents.push(FamilyLinkSummary {
                    union_id: u.id,
                    union_type: u.union_type,
                    relationship_kind: kind,
                    person: pb.clone(),
                });
            }
        }
    }

    let mut partners = Vec::new();
    let own_union_map: HashMap<Uuid, &UnionRecord> = own_unions.iter().map(|u| (u.id, u)).collect();
    for u in &own_unions {
        let other_id = if u.partner_a_id == person_id {
            u.partner_b_id
        } else {
            Some(u.partner_a_id)
        };
        if let Some(oid) = other_id {
            if let Some(other) = people_map.get(&oid) {
                partners.push(FamilyLinkSummary {
                    union_id: u.id,
                    union_type: u.union_type,
                    relationship_kind: None,
                    person: other.clone(),
                });
            }
        }
    }

    let mut children = Vec::new();
    for uc in &own_union_children {
        if let (Some(u), Some(child)) = (
            own_union_map.get(&uc.union_id),
            people_map.get(&uc.child_id),
        ) {
            children.push(FamilyLinkSummary {
                union_id: u.id,
                union_type: u.union_type,
                relationship_kind: Some(uc.relationship_kind),
                person: child.clone(),
            });
        }
    }

    let mut seen_siblings = HashSet::new();
    let mut siblings = Vec::new();
    for uc in &sibling_union_children {
        if uc.child_id != person_id && seen_siblings.insert(uc.child_id) {
            if let Some(sib) = people_map.get(&uc.child_id) {
                siblings.push(sib.clone());
            }
        }
    }

    let mut relationships = Vec::new();
    for rel in rel_records {
        let (other_id, direction) = if rel.person_a_id == person_id {
            (
                rel.person_b_id,
                if rel.is_directed {
                    RelationshipDirection::Outgoing
                } else {
                    RelationshipDirection::Undirected
                },
            )
        } else {
            (
                rel.person_a_id,
                if rel.is_directed {
                    RelationshipDirection::Incoming
                } else {
                    RelationshipDirection::Undirected
                },
            )
        };
        if let Some(other) = people_map.get(&other_id) {
            relationships.push(SocialLinkSummary {
                id: rel.id,
                relation_type: rel.relation_type,
                custom_label: rel.custom_label,
                is_directed: rel.is_directed,
                direction,
                closeness: rel.closeness,
                how_we_met: rel.how_we_met,
                since_date: rel.since_date,
                end_date: rel.end_date,
                notes: rel.notes,
                person: other.clone(),
            });
        }
    }

    Ok(PersonDetailResponse {
        person,
        parents,
        partners,
        children,
        siblings,
        unions: own_unions,
        relationships,
        circles,
    })
}

pub async fn update_person(
    pool: &PgPool,
    owner_id: Uuid,
    person_id: Uuid,
    req: UpdatePersonRequest,
) -> AppResult<Person> {
    let mut existing = people_db::get_person(pool, owner_id, person_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Person not found.".to_string()))?;

    if let Some(first_name) = req.first_name {
        let trimmed = first_name.trim().to_string();
        if trimmed.is_empty() {
            return Err(AppError::validation_field(
                "first_name",
                "First name cannot be empty.",
            ));
        }
        existing.first_name = trimmed;
    }
    if let Some(last_name) = req.last_name {
        existing.last_name = trim_opt(last_name);
    }
    if let Some(nickname) = req.nickname {
        existing.nickname = trim_opt(nickname);
    }
    if let Some(gender) = req.gender {
        existing.gender = trim_opt(gender);
    }
    if let Some(birth_date) = req.birth_date {
        existing.birth_date = birth_date;
        if birth_date.is_none() && req.birth_date_precision.is_none() {
            existing.birth_date_precision = DatePrecision::Unknown;
        }
    }
    if let Some(prec) = req.birth_date_precision {
        existing.birth_date_precision = prec;
    }
    if let Some(death_date) = req.death_date {
        existing.death_date = death_date;
        if death_date.is_none() && req.death_date_precision.is_none() {
            existing.death_date_precision = DatePrecision::Unknown;
        }
    }
    if let Some(prec) = req.death_date_precision {
        existing.death_date_precision = prec;
    }

    // Reconcile is_living with death_date
    let requested_is_living = match req.is_living {
        Some(v) => Some(v),
        None if existing.death_date.is_some() => Some(false),
        None => Some(existing.is_living),
    };
    existing.is_living = resolve_and_validate_dates(
        existing.birth_date,
        existing.death_date,
        requested_is_living,
    )?;

    if let Some(avatar_url) = req.avatar_url {
        existing.avatar_url = trim_opt(avatar_url);
    }
    if let Some(location) = req.location {
        existing.location = trim_opt(location);
    }
    if let Some(occupation) = req.occupation {
        existing.occupation = trim_opt(occupation);
    }
    if let Some(bio) = req.bio {
        existing.bio = trim_opt(bio);
    }
    if let Some(contact_info) = req.contact_info {
        existing.contact_info = contact_info;
    }

    people_db::update_person(pool, &existing)
        .await?
        .ok_or_else(|| AppError::NotFound("Person not found.".to_string()))
}

pub async fn delete_person(pool: &PgPool, owner_id: Uuid, person_id: Uuid) -> AppResult<()> {
    let deleted = people_db::delete_person(pool, owner_id, person_id).await?;
    if !deleted {
        return Err(AppError::NotFound("Person not found.".to_string()));
    }
    Ok(())
}

pub fn resolve_and_validate_dates(
    birth_date: Option<NaiveDate>,
    death_date: Option<NaiveDate>,
    is_living: Option<bool>,
) -> AppResult<bool> {
    if let (Some(b), Some(d)) = (birth_date, death_date) {
        if d < b {
            return Err(AppError::validation_field(
                "death_date",
                "Death date cannot be earlier than birth date.",
            ));
        }
    }

    match (death_date, is_living) {
        (Some(_), Some(true)) => Err(AppError::validation_field(
            "is_living",
            "A person with a death date cannot be marked as living.",
        )),
        (Some(_), _) => Ok(false),
        (None, Some(v)) => Ok(v),
        (None, None) => Ok(true),
    }
}

fn trim_opt(value: Option<String>) -> Option<String> {
    value.and_then(|s| {
        let trimmed = s.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_birth_and_death_dates_and_living_status() {
        let b = NaiveDate::from_ymd_opt(1950, 5, 10).unwrap();
        let d = NaiveDate::from_ymd_opt(2020, 8, 1).unwrap();

        assert!(!resolve_and_validate_dates(Some(b), Some(d), None).unwrap());
        assert!(!resolve_and_validate_dates(Some(b), Some(d), Some(false)).unwrap());
        assert!(resolve_and_validate_dates(Some(b), Some(d), Some(true)).is_err());
        assert!(resolve_and_validate_dates(Some(d), Some(b), Some(false)).is_err());
        assert!(!resolve_and_validate_dates(Some(b), None, Some(false)).unwrap());
        assert!(resolve_and_validate_dates(Some(b), None, None).unwrap());
    }
}
