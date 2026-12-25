use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    db::{people as people_db, unions as unions_db},
    error::{AppError, AppResult},
    models::{
        people::{QuickFamilyRelation, QuickFamilyRequest, QuickFamilyResponse},
        unions::{
            AddUnionChildRequest, ChildRelationshipKind, CreateUnionRequest, UnionChildRecord,
            UnionRecord, UnionType, UpdateUnionChildRequest, UpdateUnionRequest,
        },
    },
    services::{graph_invariants::canonical_undirected_pair, people as people_service},
};

pub async fn list_unions(pool: &PgPool, owner_id: Uuid) -> AppResult<Vec<UnionRecord>> {
    unions_db::list_unions(pool, owner_id).await
}

pub async fn create_union(
    pool: &PgPool,
    owner_id: Uuid,
    req: CreateUnionRequest,
) -> AppResult<UnionRecord> {
    if people_db::get_person(pool, owner_id, req.partner_a_id)
        .await?
        .is_none()
    {
        return Err(AppError::NotFound("Partner A not found.".to_string()));
    }

    let (partner_a_id, partner_b_id, union_type) = match req.partner_b_id {
        Some(pb_id) => {
            if people_db::get_person(pool, owner_id, pb_id)
                .await?
                .is_none()
            {
                return Err(AppError::NotFound("Partner B not found.".to_string()));
            }
            let (a, b) = canonical_undirected_pair(req.partner_a_id, pb_id)?;
            (a, Some(b), req.union_type.unwrap_or(UnionType::Marriage))
        }
        None => (
            req.partner_a_id,
            None,
            req.union_type.unwrap_or(UnionType::SingleParent),
        ),
    };

    if let (Some(start), Some(end)) = (req.start_date, req.end_date) {
        if end < start {
            return Err(AppError::validation_field(
                "end_date",
                "End date cannot be earlier than start date.",
            ));
        }
    }

    unions_db::insert_union(
        pool,
        Uuid::now_v7(),
        owner_id,
        partner_a_id,
        partner_b_id,
        union_type,
        req.start_date,
        req.end_date,
        req.notes
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    )
    .await
}

pub async fn update_union(
    pool: &PgPool,
    owner_id: Uuid,
    union_id: Uuid,
    req: UpdateUnionRequest,
) -> AppResult<UnionRecord> {
    let existing = unions_db::get_union(pool, owner_id, union_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Union not found.".to_string()))?;

    let desired_partner_b = match req.partner_b_id {
        Some(pb) => pb,
        None => existing.partner_b_id,
    };

    let (partner_a_id, partner_b_id) = match desired_partner_b {
        Some(pb_id) => {
            if people_db::get_person(pool, owner_id, pb_id)
                .await?
                .is_none()
            {
                return Err(AppError::NotFound("Partner not found.".to_string()));
            }
            let (a, b) = canonical_undirected_pair(existing.partner_a_id, pb_id)?;
            (a, Some(b))
        }
        None => (existing.partner_a_id, None),
    };

    let start_date = req.start_date.unwrap_or(existing.start_date);
    let end_date = req.end_date.unwrap_or(existing.end_date);
    if let (Some(s), Some(e)) = (start_date, end_date) {
        if e < s {
            return Err(AppError::validation_field(
                "end_date",
                "End date cannot be earlier than start date.",
            ));
        }
    }

    let union_type = req.union_type.unwrap_or(existing.union_type);
    let notes = match req.notes {
        Some(n) => n.and_then(|s| {
            let t = s.trim().to_string();
            if t.is_empty() {
                None
            } else {
                Some(t)
            }
        }),
        None => existing.notes,
    };

    unions_db::update_union(
        pool,
        owner_id,
        union_id,
        partner_a_id,
        partner_b_id,
        union_type,
        start_date,
        end_date,
        notes.as_deref(),
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Union not found.".to_string()))
}

pub async fn delete_union(pool: &PgPool, owner_id: Uuid, union_id: Uuid) -> AppResult<()> {
    let deleted = unions_db::delete_union(pool, owner_id, union_id).await?;
    if !deleted {
        return Err(AppError::NotFound("Union not found.".to_string()));
    }
    Ok(())
}

pub async fn add_union_child(
    pool: &PgPool,
    owner_id: Uuid,
    union_id: Uuid,
    req: AddUnionChildRequest,
) -> AppResult<UnionChildRecord> {
    let union = unions_db::get_union(pool, owner_id, union_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Union not found.".to_string()))?;

    if people_db::get_person(pool, owner_id, req.child_id)
        .await?
        .is_none()
    {
        return Err(AppError::NotFound("Child person not found.".to_string()));
    }

    ensure_no_ancestry_cycle(pool, owner_id, &union, req.child_id).await?;

    unions_db::insert_union_child(
        pool,
        union.id,
        req.child_id,
        req.relationship_kind
            .unwrap_or(ChildRelationshipKind::Biological),
        req.birth_order,
    )
    .await
}

pub async fn update_union_child(
    pool: &PgPool,
    owner_id: Uuid,
    union_id: Uuid,
    child_id: Uuid,
    req: UpdateUnionChildRequest,
) -> AppResult<UnionChildRecord> {
    let children = unions_db::list_children_for_unions(pool, owner_id, &[union_id]).await?;
    let existing = children
        .into_iter()
        .find(|c| c.child_id == child_id)
        .ok_or_else(|| AppError::NotFound("Child link not found in union.".to_string()))?;

    let relationship_kind = req.relationship_kind.unwrap_or(existing.relationship_kind);
    let birth_order = req.birth_order.unwrap_or(existing.birth_order);

    unions_db::update_union_child(
        pool,
        owner_id,
        union_id,
        child_id,
        relationship_kind,
        birth_order,
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Child link not found in union.".to_string()))
}

pub async fn remove_union_child(
    pool: &PgPool,
    owner_id: Uuid,
    union_id: Uuid,
    child_id: Uuid,
) -> AppResult<()> {
    let removed = unions_db::delete_union_child(pool, owner_id, union_id, child_id).await?;
    if !removed {
        return Err(AppError::NotFound(
            "Child link not found in union.".to_string(),
        ));
    }
    Ok(())
}

pub async fn quick_family(
    pool: &PgPool,
    owner_id: Uuid,
    anchor_person_id: Uuid,
    req: QuickFamilyRequest,
) -> AppResult<QuickFamilyResponse> {
    if req.existing_person_id.is_some() && req.person.is_some() {
        return Err(AppError::validation(
            "Provide either existing_person_id or person, not both.",
        ));
    }
    if req.existing_person_id.is_none() && req.person.is_none() {
        return Err(AppError::validation(
            "Provide either existing_person_id or person details.",
        ));
    }

    let mut tx = pool.begin().await?;

    if people_db::get_person(&mut *tx, owner_id, anchor_person_id)
        .await?
        .is_none()
    {
        return Err(AppError::NotFound("Anchor person not found.".to_string()));
    }

    let target_person = match (req.existing_person_id, req.person) {
        (Some(existing_id), None) => {
            if existing_id == anchor_person_id {
                return Err(AppError::validation(
                    "A person cannot be linked to themselves.",
                ));
            }
            people_db::get_person(&mut *tx, owner_id, existing_id)
                .await?
                .ok_or_else(|| AppError::NotFound("Target person not found.".to_string()))?
        }
        (None, Some(new_person_req)) => {
            let params = people_service::build_new_person_params(owner_id, new_person_req)?;
            people_db::insert_person(&mut *tx, params).await?
        }
        _ => unreachable!(),
    };

    let rel_kind = req
        .relationship_kind
        .unwrap_or(ChildRelationshipKind::Biological);

    let (union, child_link) = match req.relation {
        QuickFamilyRelation::Partner => {
            let (a, b) = canonical_undirected_pair(anchor_person_id, target_person.id)?;
            let existing_unions =
                unions_db::list_unions_for_person(&mut *tx, owner_id, anchor_person_id).await?;
            let union = if let Some(u) = existing_unions
                .iter()
                .find(|u| u.partner_a_id == a && u.partner_b_id == Some(b))
            {
                u.clone()
            } else if let Some(single) = existing_unions.iter().find(|u| {
                u.partner_b_id.is_none()
                    && u.partner_a_id == anchor_person_id
                    && u.union_type == UnionType::SingleParent
            }) {
                // Upgrade an existing single-parent union when adding the first partner
                unions_db::update_union(
                    &mut *tx,
                    owner_id,
                    single.id,
                    a,
                    Some(b),
                    req.union_type.unwrap_or(UnionType::Marriage),
                    single.start_date,
                    single.end_date,
                    single.notes.as_deref(),
                )
                .await?
                .ok_or_else(|| AppError::NotFound("Union not found.".to_string()))?
            } else {
                unions_db::insert_union(
                    &mut *tx,
                    Uuid::now_v7(),
                    owner_id,
                    a,
                    Some(b),
                    req.union_type.unwrap_or(UnionType::Marriage),
                    None,
                    None,
                    None,
                )
                .await?
            };
            (union, None)
        }
        QuickFamilyRelation::Child => {
            let union = if let Some(uid) = req.union_id {
                let u = unions_db::get_union(&mut *tx, owner_id, uid)
                    .await?
                    .ok_or_else(|| AppError::NotFound("Union not found.".to_string()))?;
                if u.partner_a_id != anchor_person_id && u.partner_b_id != Some(anchor_person_id) {
                    return Err(AppError::validation(
                        "Selected union does not include this person.",
                    ));
                }
                u
            } else {
                let existing_unions =
                    unions_db::list_unions_for_person(&mut *tx, owner_id, anchor_person_id).await?;
                if let Some(first) = existing_unions.into_iter().next() {
                    first
                } else {
                    unions_db::insert_union(
                        &mut *tx,
                        Uuid::now_v7(),
                        owner_id,
                        anchor_person_id,
                        None,
                        req.union_type.unwrap_or(UnionType::SingleParent),
                        None,
                        None,
                        None,
                    )
                    .await?
                }
            };

            ensure_no_ancestry_cycle(&mut *tx, owner_id, &union, target_person.id).await?;
            let link =
                unions_db::insert_union_child(&mut *tx, union.id, target_person.id, rel_kind, None)
                    .await?;
            (union, Some(link))
        }
        QuickFamilyRelation::Parent => {
            // Check if anchor already has a single-parent union we can upgrade with a second parent
            let parent_unions =
                unions_db::list_parent_unions_for_child(&mut *tx, owner_id, anchor_person_id)
                    .await?;
            if let Some((single, _)) = parent_unions
                .into_iter()
                .find(|(u, _)| u.partner_b_id.is_none() && u.partner_a_id != target_person.id)
            {
                let (a, b) = canonical_undirected_pair(single.partner_a_id, target_person.id)?;
                // Verify adding target_person as a parent of anchor does not create a cycle
                if unions_db::is_ancestor_of_any(
                    &mut *tx,
                    owner_id,
                    anchor_person_id,
                    &[target_person.id],
                )
                .await?
                {
                    return Err(AppError::validation(
                        "Adding this parent would create an ancestry cycle.",
                    ));
                }
                let updated = unions_db::update_union(
                    &mut *tx,
                    owner_id,
                    single.id,
                    a,
                    Some(b),
                    req.union_type.unwrap_or(UnionType::Marriage),
                    single.start_date,
                    single.end_date,
                    single.notes.as_deref(),
                )
                .await?
                .ok_or_else(|| AppError::NotFound("Union not found.".to_string()))?;
                (updated, None)
            } else {
                let union = unions_db::insert_union(
                    &mut *tx,
                    Uuid::now_v7(),
                    owner_id,
                    target_person.id,
                    None,
                    req.union_type.unwrap_or(UnionType::SingleParent),
                    None,
                    None,
                    None,
                )
                .await?;
                ensure_no_ancestry_cycle(&mut *tx, owner_id, &union, anchor_person_id).await?;
                let link = unions_db::insert_union_child(
                    &mut *tx,
                    union.id,
                    anchor_person_id,
                    rel_kind,
                    None,
                )
                .await?;
                (union, Some(link))
            }
        }
        QuickFamilyRelation::Sibling => {
            let parent_unions =
                unions_db::list_parent_unions_for_child(&mut *tx, owner_id, anchor_person_id)
                    .await?;
            let (parent_union, _) = parent_unions.into_iter().next().ok_or_else(|| {
                AppError::validation(
                    "Add at least one parent first so siblings can share a family union.",
                )
            })?;
            ensure_no_ancestry_cycle(&mut *tx, owner_id, &parent_union, target_person.id).await?;
            let link = unions_db::insert_union_child(
                &mut *tx,
                parent_union.id,
                target_person.id,
                rel_kind,
                None,
            )
            .await?;
            (parent_union, Some(link))
        }
    };

    tx.commit().await?;

    Ok(QuickFamilyResponse {
        person: target_person,
        union,
        child_link,
    })
}

async fn ensure_no_ancestry_cycle<'e, E>(
    executor: E,
    owner_id: Uuid,
    union: &UnionRecord,
    child_id: Uuid,
) -> AppResult<()>
where
    E: sqlx::PgExecutor<'e>,
{
    if child_id == union.partner_a_id || union.partner_b_id == Some(child_id) {
        return Err(AppError::validation(
            "A person cannot be their own parent or child.",
        ));
    }

    let mut targets = vec![union.partner_a_id];
    if let Some(pb) = union.partner_b_id {
        targets.push(pb);
    }

    if unions_db::is_ancestor_of_any(executor, owner_id, child_id, &targets).await? {
        return Err(AppError::validation(
            "Adding this child would create an ancestry cycle.",
        ));
    }

    Ok(())
}
