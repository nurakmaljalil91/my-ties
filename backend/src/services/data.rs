use std::collections::HashMap;

use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    db::{
        circles as circles_db, events as events_db, people as people_db, relationships as rel_db,
        unions as unions_db,
    },
    error::{AppError, AppResult},
    models::{
        data::{ExportBundle, ImportSummary},
        people::ContactInfo,
        unions::{ChildRelationshipKind, UnionType},
    },
    services::{
        gedcom, graph_invariants::canonical_undirected_pair, people as people_service,
        relationships as rel_service,
    },
};

pub async fn export_json(pool: &PgPool, owner_id: Uuid) -> AppResult<ExportBundle> {
    let people = people_db::list_all_people(pool, owner_id).await?;
    let unions = unions_db::list_unions(pool, owner_id).await?;
    let union_ids: Vec<Uuid> = unions.iter().map(|u| u.id).collect();
    let union_children = unions_db::list_children_for_unions(pool, owner_id, &union_ids).await?;
    let relationships = rel_db::list_relationships(pool, owner_id, None, None, None).await?;
    let circles = circles_db::list_circles(pool, owner_id).await?;
    let person_circles = circles_db::list_all_person_circles(pool, owner_id).await?;
    let life_events = events_db::list_events(pool, owner_id, None).await?;
    let life_event_participants = events_db::list_all_event_participants(pool, owner_id).await?;

    Ok(ExportBundle {
        version: "1.0".to_string(),
        exported_at: Utc::now(),
        people,
        unions,
        union_children,
        relationships,
        circles,
        person_circles,
        life_events,
        life_event_participants,
    })
}

pub async fn import_json(
    pool: &PgPool,
    owner_id: Uuid,
    bundle: ExportBundle,
) -> AppResult<ImportSummary> {
    let mut tx = pool.begin().await?;
    let mut summary = ImportSummary::default();

    // 1. Import people with fresh UUIDv7 IDs (never overwrite existing self anchor)
    let mut person_id_map: HashMap<Uuid, Uuid> = HashMap::new();
    for p in bundle.people {
        let first_name = p.first_name.trim().to_string();
        if first_name.is_empty() {
            continue;
        }
        let is_living = people_service::resolve_and_validate_dates(
            p.birth_date,
            p.death_date,
            Some(p.is_living),
        )
        .unwrap_or(p.death_date.is_none());

        let new_id = Uuid::now_v7();
        people_db::insert_person(
            &mut *tx,
            people_db::NewPersonParams {
                id: new_id,
                owner_id,
                first_name,
                last_name: p.last_name,
                nickname: p.nickname,
                gender: p.gender,
                birth_date: p.birth_date,
                birth_date_precision: p.birth_date_precision,
                death_date: p.death_date,
                death_date_precision: p.death_date_precision,
                is_living,
                avatar_url: None,
                location: p.location,
                occupation: p.occupation,
                bio: p.bio,
                contact_info: p.contact_info,
            },
        )
        .await?;
        person_id_map.insert(p.id, new_id);
        summary.people_imported += 1;
    }

    // 2. Import unions with canonical ordering
    let mut union_id_map: HashMap<Uuid, Uuid> = HashMap::new();
    for u in bundle.unions {
        let Some(&mapped_a) = person_id_map.get(&u.partner_a_id) else {
            continue;
        };
        let (partner_a_id, partner_b_id) = match u.partner_b_id {
            Some(old_b) => {
                let Some(&mapped_b) = person_id_map.get(&old_b) else {
                    continue;
                };
                match canonical_undirected_pair(mapped_a, mapped_b) {
                    Ok((a, b)) => (a, Some(b)),
                    Err(_) => continue,
                }
            }
            None => (mapped_a, None),
        };

        let new_union_id = Uuid::now_v7();
        unions_db::insert_union(
            &mut *tx,
            new_union_id,
            owner_id,
            partner_a_id,
            partner_b_id,
            u.union_type,
            u.start_date,
            u.end_date,
            u.notes.as_deref(),
        )
        .await?;
        union_id_map.insert(u.id, new_union_id);
        summary.unions_imported += 1;
    }

    // 3. Import union children (skipping any cycle)
    for uc in bundle.union_children {
        let (Some(&new_uid), Some(&new_cid)) = (
            union_id_map.get(&uc.union_id),
            person_id_map.get(&uc.child_id),
        ) else {
            continue;
        };
        let Some(u) = unions_db::get_union(&mut *tx, owner_id, new_uid).await? else {
            continue;
        };
        if new_cid == u.partner_a_id || u.partner_b_id == Some(new_cid) {
            continue;
        }
        let mut targets = vec![u.partner_a_id];
        if let Some(pb) = u.partner_b_id {
            targets.push(pb);
        }
        if unions_db::is_ancestor_of_any(&mut *tx, owner_id, new_cid, &targets).await? {
            continue;
        }
        if unions_db::insert_union_child(
            &mut *tx,
            new_uid,
            new_cid,
            uc.relationship_kind,
            uc.birth_order,
        )
        .await
        .is_ok()
        {
            summary.union_children_imported += 1;
        }
    }

    // 4. Import social & romantic relationships
    for r in bundle.relationships {
        let (Some(&mapped_a), Some(&mapped_b)) = (
            person_id_map.get(&r.person_a_id),
            person_id_map.get(&r.person_b_id),
        ) else {
            continue;
        };
        let is_directed = if r.relation_type.is_romantic() {
            false
        } else {
            r.is_directed
        };
        let Ok((a, b)) = rel_service::normalize_relationship_pair(mapped_a, mapped_b, is_directed)
        else {
            continue;
        };
        let custom_label = match rel_service::validate_custom_label(r.relation_type, r.custom_label)
        {
            Ok(lbl) => lbl,
            Err(_) => continue,
        };
        let closeness = r.closeness.filter(|c| (1..=5).contains(c));
        let (since_date, end_date) = match (r.since_date, r.end_date) {
            (Some(s), Some(e)) if e < s => (Some(s), None),
            pair => pair,
        };

        if rel_db::insert_relationship(
            &mut *tx,
            Uuid::now_v7(),
            owner_id,
            a,
            b,
            r.relation_type,
            custom_label.as_deref(),
            is_directed,
            closeness,
            r.how_we_met.as_deref(),
            since_date,
            end_date,
            r.notes.as_deref(),
        )
        .await
        .is_ok()
        {
            summary.relationships_imported += 1;
        }
    }

    // 5. Import circles (reuse existing circle if name already exists)
    let existing_circles = circles_db::list_circles(pool, owner_id).await?;
    let mut existing_by_name: HashMap<String, Uuid> = existing_circles
        .into_iter()
        .map(|c| (c.name.to_lowercase(), c.id))
        .collect();
    let mut circle_id_map: HashMap<Uuid, Uuid> = HashMap::new();

    for c in bundle.circles {
        let trimmed = c.name.trim();
        if trimmed.is_empty() {
            continue;
        }
        let key = trimmed.to_lowercase();
        if let Some(&existing_id) = existing_by_name.get(&key) {
            circle_id_map.insert(c.id, existing_id);
        } else {
            let new_cid = Uuid::now_v7();
            circles_db::insert_circle(
                &mut *tx,
                new_cid,
                owner_id,
                trimmed,
                c.description.as_deref(),
                &c.color,
                c.icon.as_deref(),
            )
            .await?;
            existing_by_name.insert(key, new_cid);
            circle_id_map.insert(c.id, new_cid);
            summary.circles_imported += 1;
        }
    }

    for pc in bundle.person_circles {
        if let (Some(&new_pid), Some(&new_cid)) = (
            person_id_map.get(&pc.person_id),
            circle_id_map.get(&pc.circle_id),
        ) {
            circles_db::insert_person_circle(
                &mut *tx,
                new_pid,
                new_cid,
                pc.role.as_deref(),
                pc.joined_at,
            )
            .await?;
        }
    }

    // 6. Import life events & participants
    let mut event_id_map: HashMap<Uuid, Uuid> = HashMap::new();
    for ev in bundle.life_events {
        let title = ev.title.trim();
        if title.is_empty() {
            continue;
        }
        let new_eid = Uuid::now_v7();
        events_db::insert_event(
            &mut *tx,
            new_eid,
            owner_id,
            title,
            &ev.event_type,
            ev.event_date,
            ev.location.as_deref(),
            ev.notes.as_deref(),
        )
        .await?;
        event_id_map.insert(ev.id, new_eid);
        summary.events_imported += 1;
    }

    for part in bundle.life_event_participants {
        if let (Some(&new_eid), Some(&new_pid)) = (
            event_id_map.get(&part.event_id),
            person_id_map.get(&part.person_id),
        ) {
            events_db::insert_event_participant(&mut *tx, new_eid, new_pid, part.role.as_deref())
                .await?;
        }
    }

    tx.commit().await?;
    Ok(summary)
}

pub async fn export_gedcom(pool: &PgPool, owner_id: Uuid) -> AppResult<String> {
    let people = people_db::list_all_people(pool, owner_id).await?;
    let unions = unions_db::list_unions(pool, owner_id).await?;
    let union_ids: Vec<Uuid> = unions.iter().map(|u| u.id).collect();
    let union_children = unions_db::list_children_for_unions(pool, owner_id, &union_ids).await?;
    Ok(gedcom::export_gedcom(&people, &unions, &union_children))
}

pub async fn import_gedcom(
    pool: &PgPool,
    owner_id: Uuid,
    gedcom_text: &str,
) -> AppResult<ImportSummary> {
    if gedcom_text.trim().is_empty() {
        return Err(AppError::validation("GEDCOM content cannot be empty."));
    }

    let parsed = gedcom::parse_gedcom(gedcom_text);
    if parsed.people.is_empty() {
        return Err(AppError::validation(
            "No INDI person records were found in the GEDCOM file.",
        ));
    }

    let mut tx = pool.begin().await?;
    let mut summary = ImportSummary::default();
    let mut xref_map: HashMap<String, Uuid> = HashMap::new();

    for p in parsed.people {
        let (birth_date, death_date) = match (p.birth_date, p.death_date) {
            (Some(b), Some(d)) if d < b => (Some(b), None),
            pair => pair,
        };
        let is_living = if death_date.is_some() {
            false
        } else {
            p.is_living
        };

        let new_id = Uuid::now_v7();
        people_db::insert_person(
            &mut *tx,
            people_db::NewPersonParams {
                id: new_id,
                owner_id,
                first_name: p.first_name,
                last_name: p.last_name,
                nickname: None,
                gender: p.gender,
                birth_date,
                birth_date_precision: p.birth_date_precision,
                death_date,
                death_date_precision: p.death_date_precision,
                is_living,
                avatar_url: None,
                location: None,
                occupation: p.occupation,
                bio: p.bio,
                contact_info: ContactInfo::default(),
            },
        )
        .await?;
        xref_map.insert(p.xref, new_id);
        summary.people_imported += 1;
    }

    for f in parsed.families {
        let Some(pa_id) = f
            .partner_a_xref
            .as_ref()
            .and_then(|x| xref_map.get(x))
            .copied()
        else {
            continue;
        };
        let pb_opt = f
            .partner_b_xref
            .as_ref()
            .and_then(|x| xref_map.get(x))
            .copied();

        let (partner_a_id, partner_b_id, union_type) = match pb_opt {
            Some(pb_id) => match canonical_undirected_pair(pa_id, pb_id) {
                Ok((a, b)) => (a, Some(b), f.union_type),
                Err(_) => continue,
            },
            None => (pa_id, None, UnionType::SingleParent),
        };

        let union = unions_db::insert_union(
            &mut *tx,
            Uuid::now_v7(),
            owner_id,
            partner_a_id,
            partner_b_id,
            union_type,
            f.start_date,
            f.end_date,
            None,
        )
        .await?;
        summary.unions_imported += 1;

        for child_xref in f.child_xrefs {
            let Some(&child_id) = xref_map.get(&child_xref) else {
                continue;
            };
            if child_id == union.partner_a_id || union.partner_b_id == Some(child_id) {
                continue;
            }
            let mut targets = vec![union.partner_a_id];
            if let Some(pb) = union.partner_b_id {
                targets.push(pb);
            }
            if unions_db::is_ancestor_of_any(&mut *tx, owner_id, child_id, &targets).await? {
                continue;
            }
            if unions_db::insert_union_child(
                &mut *tx,
                union.id,
                child_id,
                ChildRelationshipKind::Biological,
                None,
            )
            .await
            .is_ok()
            {
                summary.union_children_imported += 1;
            }
        }
    }

    tx.commit().await?;
    Ok(summary)
}
