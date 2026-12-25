use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{Duration, Utc};
use password_hash::rand_core::{OsRng, RngCore};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    db::{circles as circles_db, graph as graph_db, people as people_db, shares as shares_db},
    error::{AppError, AppResult},
    models::{
        graph::NetworkGraphQuery,
        people::{
            CreatePersonRequest, DatePrecision, Person, QuickFamilyRelation, QuickFamilyRequest,
        },
        shares::{
            ContributionStatus, CreateShareLinkRequest, PublicNetworkEdge, PublicPerson,
            PublicShareResponse, PublicUnion, PublicUnionChild, ShareContributionRecord,
            ShareLinkWithCounts, ShareScope, SubmitContributionRequest,
        },
    },
    services::{graph as graph_service, people as people_service, unions as unions_service},
};

pub fn generate_share_token() -> String {
    let mut bytes = [0u8; 24];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn strip_person_for_public(person: &Person, include_dates: bool) -> PublicPerson {
    PublicPerson {
        id: person.id,
        first_name: person.first_name.clone(),
        last_name: person.last_name.clone(),
        nickname: person.nickname.clone(),
        gender: person.gender.clone(),
        birth_date: if include_dates {
            person.birth_date
        } else {
            None
        },
        birth_date_precision: if include_dates {
            person.birth_date_precision
        } else {
            DatePrecision::Unknown
        },
        death_date: if include_dates {
            person.death_date
        } else {
            None
        },
        death_date_precision: if include_dates {
            person.death_date_precision
        } else {
            DatePrecision::Unknown
        },
        is_living: person.is_living,
        location: person.location.clone(),
        occupation: person.occupation.clone(),
    }
}

pub async fn list_share_links(
    pool: &PgPool,
    owner_id: Uuid,
) -> AppResult<Vec<ShareLinkWithCounts>> {
    shares_db::list_share_links(pool, owner_id).await
}

pub async fn create_share_link(
    pool: &PgPool,
    owner_id: Uuid,
    req: CreateShareLinkRequest,
) -> AppResult<ShareLinkWithCounts> {
    let title = req.title.trim();
    if title.is_empty() {
        return Err(AppError::validation_field(
            "title",
            "Share title is required.",
        ));
    }

    let (root_person_id, circle_id) = match req.scope {
        ShareScope::FamilyBranch => {
            let pid = req.root_person_id.ok_or_else(|| {
                AppError::validation_field(
                    "root_person_id",
                    "root_person_id is required for a family branch share.",
                )
            })?;
            if people_db::get_person(pool, owner_id, pid).await?.is_none() {
                return Err(AppError::NotFound("Root person not found.".to_string()));
            }
            (Some(pid), None)
        }
        ShareScope::Circle => {
            let cid = req.circle_id.ok_or_else(|| {
                AppError::validation_field("circle_id", "circle_id is required for a circle share.")
            })?;
            if circles_db::get_circle(pool, owner_id, cid).await?.is_none() {
                return Err(AppError::NotFound("Circle not found.".to_string()));
            }
            (None, Some(cid))
        }
    };

    let up_depth = req.up_depth.unwrap_or(4).clamp(0, 10);
    let down_depth = req.down_depth.unwrap_or(4).clamp(0, 10);
    let include_dates = req.include_dates.unwrap_or(true);
    let allow_contributions = req.allow_contributions.unwrap_or(false);
    let expires_at = match req.expires_in_days {
        Some(days) if days <= 0 => {
            return Err(AppError::validation_field(
                "expires_in_days",
                "Expiration must be at least 1 day.",
            ))
        }
        Some(days) => Some(Utc::now() + Duration::days(days.min(3650))),
        None => None,
    };

    let token = generate_share_token();

    shares_db::insert_share_link(
        pool,
        Uuid::now_v7(),
        owner_id,
        &token,
        title,
        req.scope,
        root_person_id,
        circle_id,
        up_depth,
        down_depth,
        include_dates,
        allow_contributions,
        expires_at,
    )
    .await
}

pub async fn revoke_share_link(pool: &PgPool, owner_id: Uuid, share_id: Uuid) -> AppResult<()> {
    let revoked = shares_db::revoke_share_link(pool, owner_id, share_id).await?;
    if !revoked {
        return Err(AppError::NotFound("Share link not found.".to_string()));
    }
    Ok(())
}

pub async fn get_public_share(pool: &PgPool, token: &str) -> AppResult<PublicShareResponse> {
    let share = shares_db::get_active_share_link_by_token(pool, token)
        .await?
        .ok_or_else(|| AppError::NotFound("Share link not found or expired.".to_string()))?;

    match share.scope {
        ShareScope::FamilyBranch => {
            let root_id = share
                .root_person_id
                .ok_or_else(|| AppError::NotFound("Share target not found.".to_string()))?;
            let sub = graph_db::fetch_family_subgraph(
                pool,
                share.owner_id,
                root_id,
                i32::from(share.up_depth),
                i32::from(share.down_depth),
            )
            .await?;

            Ok(PublicShareResponse {
                title: share.title,
                scope: share.scope,
                root_person_id: Some(root_id),
                circle_name: None,
                circle_color: None,
                allow_contributions: share.allow_contributions,
                people: sub
                    .people
                    .iter()
                    .map(|p| strip_person_for_public(p, share.include_dates))
                    .collect(),
                unions: sub
                    .unions
                    .into_iter()
                    .map(|u| PublicUnion {
                        id: u.id,
                        partner_a_id: u.partner_a_id,
                        partner_b_id: u.partner_b_id,
                        union_type: u.union_type,
                    })
                    .collect(),
                union_children: sub
                    .union_children
                    .into_iter()
                    .map(|uc| PublicUnionChild {
                        union_id: uc.union_id,
                        child_id: uc.child_id,
                        relationship_kind: uc.relationship_kind,
                        birth_order: uc.birth_order,
                    })
                    .collect(),
                edges: Vec::new(),
            })
        }
        ShareScope::Circle => {
            let circle_id = share
                .circle_id
                .ok_or_else(|| AppError::NotFound("Share target not found.".to_string()))?;
            let circle = circles_db::get_circle(pool, share.owner_id, circle_id)
                .await?
                .ok_or_else(|| AppError::NotFound("Shared circle no longer exists.".to_string()))?;

            let net = graph_service::get_network_graph(
                pool,
                share.owner_id,
                NetworkGraphQuery {
                    circle_ids: Some(circle_id.to_string()),
                    include_family: Some(false),
                    min_closeness: None,
                },
            )
            .await?;

            Ok(PublicShareResponse {
                title: share.title,
                scope: share.scope,
                root_person_id: None,
                circle_name: Some(circle.name),
                circle_color: Some(circle.color),
                allow_contributions: share.allow_contributions,
                people: net
                    .nodes
                    .iter()
                    .map(|n| strip_person_for_public(&n.person, share.include_dates))
                    .collect(),
                unions: Vec::new(),
                union_children: Vec::new(),
                edges: net
                    .edges
                    .into_iter()
                    .map(|e| PublicNetworkEdge {
                        id: e.id,
                        source: e.source,
                        target: e.target,
                        category: e.category,
                        relation_type: e.relation_type,
                        label: e.label,
                    })
                    .collect(),
            })
        }
    }
}

pub async fn submit_contribution(
    pool: &PgPool,
    token: &str,
    req: SubmitContributionRequest,
) -> AppResult<ShareContributionRecord> {
    let share = shares_db::get_active_share_link_by_token(pool, token)
        .await?
        .ok_or_else(|| AppError::NotFound("Share link not found or expired.".to_string()))?;

    if !share.allow_contributions {
        return Err(AppError::Forbidden(
            "Contributions are disabled for this share link.".to_string(),
        ));
    }

    let contributor_name = req.contributor_name.trim();
    if contributor_name.is_empty() {
        return Err(AppError::validation_field(
            "contributor_name",
            "Please enter your name.",
        ));
    }

    let note = req.note.trim();
    if note.is_empty() {
        return Err(AppError::validation_field(
            "note",
            "Please include a short note describing your suggestion.",
        ));
    }

    if let Some(target_id) = req.target_person_id {
        if people_db::get_person(pool, share.owner_id, target_id)
            .await?
            .is_none()
        {
            return Err(AppError::NotFound("Target person not found.".to_string()));
        }
    }

    if let Some(ref rel) = req.relation {
        if parse_quick_relation(rel).is_none() {
            return Err(AppError::validation_field(
                "relation",
                "Relation must be one of parent, partner, child, or sibling.",
            ));
        }
    }

    if let (Some(b), Some(d)) = (req.proposed_birth_date, req.proposed_death_date) {
        if d < b {
            return Err(AppError::validation_field(
                "proposed_death_date",
                "Death date cannot be earlier than birth date.",
            ));
        }
    }

    shares_db::insert_contribution(
        pool,
        Uuid::now_v7(),
        share.id,
        share.owner_id,
        contributor_name,
        req.target_person_id,
        req.relation
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
        req.proposed_first_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
        req.proposed_last_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
        req.proposed_birth_date,
        req.proposed_death_date,
        note,
    )
    .await
}

pub async fn list_contributions(
    pool: &PgPool,
    owner_id: Uuid,
    share_id: Uuid,
) -> AppResult<Vec<ShareContributionRecord>> {
    if shares_db::get_share_link_by_id(pool, owner_id, share_id)
        .await?
        .is_none()
    {
        return Err(AppError::NotFound("Share link not found.".to_string()));
    }
    shares_db::list_contributions(pool, owner_id, share_id).await
}

pub async fn approve_contribution(
    pool: &PgPool,
    owner_id: Uuid,
    share_id: Uuid,
    contrib_id: Uuid,
) -> AppResult<ShareContributionRecord> {
    let contrib = shares_db::get_contribution(pool, owner_id, share_id, contrib_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Contribution not found.".to_string()))?;

    if contrib.status != ContributionStatus::Pending {
        return Err(AppError::Conflict(
            "Contribution has already been processed.".to_string(),
        ));
    }

    // If the suggestion includes a new person name, automatically add/link them!
    if let Some(first_name) = contrib
        .proposed_first_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let person_req = CreatePersonRequest {
            first_name: first_name.to_string(),
            last_name: contrib.proposed_last_name.clone(),
            nickname: None,
            gender: None,
            birth_date: contrib.proposed_birth_date,
            birth_date_precision: contrib.proposed_birth_date.map(|_| DatePrecision::Exact),
            death_date: contrib.proposed_death_date,
            death_date_precision: contrib.proposed_death_date.map(|_| DatePrecision::Exact),
            is_living: Some(contrib.proposed_death_date.is_none()),
            avatar_url: None,
            location: None,
            occupation: None,
            bio: Some(format!(
                "Suggested by {}: {}",
                contrib.contributor_name, contrib.note
            )),
            contact_info: None,
        };

        if let (Some(target_id), Some(rel_str)) =
            (contrib.target_person_id, contrib.relation.as_deref())
        {
            if let Some(relation) = parse_quick_relation(rel_str) {
                unions_service::quick_family(
                    pool,
                    owner_id,
                    target_id,
                    QuickFamilyRequest {
                        relation,
                        existing_person_id: None,
                        person: Some(person_req),
                        union_id: None,
                        union_type: None,
                        relationship_kind: None,
                    },
                )
                .await?;
            } else {
                people_service::create_person(pool, owner_id, person_req).await?;
            }
        } else {
            people_service::create_person(pool, owner_id, person_req).await?;
        }
    }

    shares_db::update_contribution_status(
        pool,
        owner_id,
        share_id,
        contrib_id,
        ContributionStatus::Approved,
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Contribution not found.".to_string()))
}

pub async fn dismiss_contribution(
    pool: &PgPool,
    owner_id: Uuid,
    share_id: Uuid,
    contrib_id: Uuid,
) -> AppResult<ShareContributionRecord> {
    shares_db::update_contribution_status(
        pool,
        owner_id,
        share_id,
        contrib_id,
        ContributionStatus::Dismissed,
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Contribution not found.".to_string()))
}

fn parse_quick_relation(raw: &str) -> Option<QuickFamilyRelation> {
    match raw.trim().to_lowercase().as_str() {
        "parent" => Some(QuickFamilyRelation::Parent),
        "partner" => Some(QuickFamilyRelation::Partner),
        "child" => Some(QuickFamilyRelation::Child),
        "sibling" => Some(QuickFamilyRelation::Sibling),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::people::ContactInfo;
    use chrono::NaiveDate;

    #[test]
    fn generates_unique_url_safe_tokens_and_strips_private_person_fields() {
        let t1 = generate_share_token();
        let t2 = generate_share_token();
        assert_ne!(t1, t2);
        assert!(t1.len() >= 32);

        let person = Person {
            id: Uuid::now_v7(),
            owner_id: Uuid::now_v7(),
            first_name: "Alice".to_string(),
            last_name: Some("Rahman".to_string()),
            nickname: None,
            gender: Some("female".to_string()),
            birth_date: NaiveDate::from_ymd_opt(1994, 6, 14),
            birth_date_precision: DatePrecision::Exact,
            death_date: None,
            death_date_precision: DatePrecision::Unknown,
            is_living: true,
            is_self: true,
            avatar_url: Some("/api/v1/people/1/avatar".to_string()),
            location: Some("KL".to_string()),
            occupation: Some("Architect".to_string()),
            bio: Some("Private personal note".to_string()),
            contact_info: ContactInfo {
                email: Some("secret@example.com".to_string()),
                phone: Some("+60123456789".to_string()),
                social: Default::default(),
            },
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let public_no_dates = strip_person_for_public(&person, false);
        let serialized = serde_json::to_string(&public_no_dates).unwrap();
        assert!(!serialized.contains("Private personal note"));
        assert!(!serialized.contains("secret@example.com"));
        assert!(!serialized.contains("+60123456789"));
        assert!(public_no_dates.birth_date.is_none());
    }
}
