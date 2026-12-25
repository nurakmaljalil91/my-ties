use std::collections::{HashMap, HashSet};

use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    db::{
        circles as circles_db, graph as graph_db, people as people_db, relationships as rel_db,
        unions as unions_db, users as users_db,
    },
    error::{AppError, AppResult},
    models::{
        graph::{
            FamilyGraphQuery, FamilyGraphResponse, GraphStatsResponse, NetworkEdge,
            NetworkEdgeCategory, NetworkGraphQuery, NetworkGraphResponse, NetworkNode, PathEdge,
            PathScope, PathStep, ShortestPathQuery, ShortestPathResponse,
        },
        people::PersonSummary,
        relationships::SocialRelationType,
        unions::UnionType,
    },
    services::relationships::validate_closeness,
};

const DEFAULT_DEPTH: i32 = 4;
const MAX_DEPTH: i32 = 10;
const DEFAULT_PATH_MAX_DEPTH: i32 = 8;
const MAX_PATH_DEPTH: i32 = 12;

pub async fn get_family_graph(
    pool: &PgPool,
    owner_id: Uuid,
    query: FamilyGraphQuery,
) -> AppResult<FamilyGraphResponse> {
    let up_depth = query.up_depth.unwrap_or(DEFAULT_DEPTH).clamp(0, MAX_DEPTH);
    let down_depth = query
        .down_depth
        .unwrap_or(DEFAULT_DEPTH)
        .clamp(0, MAX_DEPTH);

    let root_person_id = match query.root_person_id {
        Some(pid) => {
            if people_db::get_person(pool, owner_id, pid).await?.is_none() {
                return Err(AppError::NotFound("Root person not found.".to_string()));
            }
            Some(pid)
        }
        None => match users_db::find_self_person_id(pool, owner_id).await? {
            Some(id) => Some(id),
            None => people_db::find_first_person_id(pool, owner_id).await?,
        },
    };

    let Some(root_id) = root_person_id else {
        return Ok(FamilyGraphResponse {
            root_person_id: None,
            people: Vec::new(),
            unions: Vec::new(),
            union_children: Vec::new(),
        });
    };

    let subgraph =
        graph_db::fetch_family_subgraph(pool, owner_id, root_id, up_depth, down_depth).await?;

    Ok(FamilyGraphResponse {
        root_person_id: Some(root_id),
        people: subgraph.people,
        unions: subgraph.unions,
        union_children: subgraph.union_children,
    })
}

pub async fn get_network_graph(
    pool: &PgPool,
    owner_id: Uuid,
    query: NetworkGraphQuery,
) -> AppResult<NetworkGraphResponse> {
    if let Some(min_c) = query.min_closeness {
        validate_closeness(min_c)?;
    }

    let filter_circles = parse_circle_ids(query.circle_ids.as_deref())?;
    let include_family = query.include_family.unwrap_or(true);

    let all_people = people_db::list_all_people(pool, owner_id).await?;
    let circles = circles_db::list_circles(pool, owner_id).await?;
    let memberships = circles_db::list_all_memberships(pool, owner_id).await?;

    let mut circles_by_person: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for (person_id, circle_id) in memberships {
        circles_by_person
            .entry(person_id)
            .or_default()
            .push(circle_id);
    }

    let filtered_people: Vec<_> = if filter_circles.is_empty() {
        all_people
    } else {
        all_people
            .into_iter()
            .filter(|p| {
                p.is_self
                    || circles_by_person
                        .get(&p.id)
                        .is_some_and(|cids| cids.iter().any(|cid| filter_circles.contains(cid)))
            })
            .collect()
    };

    let visible_ids: HashSet<Uuid> = filtered_people.iter().map(|p| p.id).collect();
    let mut edges: Vec<NetworkEdge> = Vec::new();

    // 1. Social & romantic edges
    let relationships =
        rel_db::list_relationships(pool, owner_id, None, None, query.min_closeness).await?;
    for rel in relationships {
        if !visible_ids.contains(&rel.person_a_id) || !visible_ids.contains(&rel.person_b_id) {
            continue;
        }
        let category = if rel.relation_type.is_romantic() {
            NetworkEdgeCategory::Romantic
        } else {
            NetworkEdgeCategory::Social
        };
        let label = rel
            .custom_label
            .clone()
            .unwrap_or_else(|| social_type_label(rel.relation_type).to_string());
        edges.push(NetworkEdge {
            id: format!("rel:{}", rel.id),
            source: rel.person_a_id,
            target: rel.person_b_id,
            category,
            relation_type: social_type_slug(rel.relation_type).to_string(),
            label,
            is_directed: rel.is_directed,
            closeness: rel.closeness,
            how_we_met: rel.how_we_met,
            since_date: rel.since_date,
            end_date: rel.end_date,
        });
    }

    // 2. Family edges (partner + parent-child) when include_family is true
    if include_family {
        let unions = unions_db::list_unions(pool, owner_id).await?;
        let union_ids: Vec<Uuid> = unions.iter().map(|u| u.id).collect();
        let union_children =
            unions_db::list_children_for_unions(pool, owner_id, &union_ids).await?;
        let union_map: HashMap<Uuid, _> = unions.iter().map(|u| (u.id, u)).collect();

        for u in &unions {
            if let Some(pb) = u.partner_b_id {
                if visible_ids.contains(&u.partner_a_id) && visible_ids.contains(&pb) {
                    edges.push(NetworkEdge {
                        id: format!("union-partner:{}", u.id),
                        source: u.partner_a_id,
                        target: pb,
                        category: NetworkEdgeCategory::Family,
                        relation_type: union_type_slug(u.union_type).to_string(),
                        label: union_type_label(u.union_type).to_string(),
                        is_directed: false,
                        closeness: Some(5),
                        how_we_met: None,
                        since_date: u.start_date,
                        end_date: u.end_date,
                    });
                }
            }
        }

        for uc in union_children {
            let Some(u) = union_map.get(&uc.union_id) else {
                continue;
            };
            if !visible_ids.contains(&uc.child_id) {
                continue;
            }
            if visible_ids.contains(&u.partner_a_id) {
                edges.push(NetworkEdge {
                    id: format!("union-child:{}:{}:{}", u.id, u.partner_a_id, uc.child_id),
                    source: u.partner_a_id,
                    target: uc.child_id,
                    category: NetworkEdgeCategory::Family,
                    relation_type: "parent_of".to_string(),
                    label: "parent".to_string(),
                    is_directed: true,
                    closeness: Some(5),
                    how_we_met: None,
                    since_date: None,
                    end_date: None,
                });
            }
            if let Some(pb) = u.partner_b_id {
                if visible_ids.contains(&pb) {
                    edges.push(NetworkEdge {
                        id: format!("union-child:{}:{}:{}", u.id, pb, uc.child_id),
                        source: pb,
                        target: uc.child_id,
                        category: NetworkEdgeCategory::Family,
                        relation_type: "parent_of".to_string(),
                        label: "parent".to_string(),
                        is_directed: true,
                        closeness: Some(5),
                        how_we_met: None,
                        since_date: None,
                        end_date: None,
                    });
                }
            }
        }
    }

    let mut degree_map: HashMap<Uuid, i32> = HashMap::new();
    for edge in &edges {
        *degree_map.entry(edge.source).or_insert(0) += 1;
        *degree_map.entry(edge.target).or_insert(0) += 1;
    }

    let nodes = filtered_people
        .into_iter()
        .map(|person| {
            let pid = person.id;
            let circle_ids = circles_by_person.remove(&pid).unwrap_or_default();
            let degree = *degree_map.get(&pid).unwrap_or(&0);
            NetworkNode {
                person,
                circle_ids,
                degree,
            }
        })
        .collect();

    Ok(NetworkGraphResponse {
        nodes,
        edges,
        circles,
    })
}

pub async fn get_shortest_path(
    pool: &PgPool,
    owner_id: Uuid,
    query: ShortestPathQuery,
) -> AppResult<ShortestPathResponse> {
    let from_person = people_db::get_person(pool, owner_id, query.from)
        .await?
        .ok_or_else(|| AppError::NotFound("Start person not found.".to_string()))?;
    let _to_person = people_db::get_person(pool, owner_id, query.to)
        .await?
        .ok_or_else(|| AppError::NotFound("Target person not found.".to_string()))?;

    if query.from == query.to {
        return Ok(ShortestPathResponse {
            found: true,
            degrees: Some(0),
            steps: vec![PathStep {
                person: PersonSummary::from(&from_person),
                edge: None,
            }],
        });
    }

    let scope = query.scope.unwrap_or(PathScope::All);
    let max_depth = query
        .max_depth
        .unwrap_or(DEFAULT_PATH_MAX_DEPTH)
        .clamp(1, MAX_PATH_DEPTH);

    let Some(row) =
        graph_db::find_shortest_path(pool, owner_id, query.from, query.to, scope, max_depth)
            .await?
    else {
        return Ok(ShortestPathResponse {
            found: false,
            degrees: None,
            steps: Vec::new(),
        });
    };

    let path_people = people_db::list_people_by_ids(pool, owner_id, &row.path_nodes).await?;
    let people_map: HashMap<Uuid, PersonSummary> = path_people
        .iter()
        .map(|p| (p.id, PersonSummary::from(p)))
        .collect();

    let mut steps = Vec::with_capacity(row.path_nodes.len());
    for (idx, node_id) in row.path_nodes.iter().enumerate() {
        let Some(person) = people_map.get(node_id) else {
            continue;
        };
        let edge = if idx == 0 {
            None
        } else {
            let e_idx = idx - 1;
            let category = match row.path_categories.get(e_idx).map(String::as_str) {
                Some("family") => NetworkEdgeCategory::Family,
                Some("romantic") => NetworkEdgeCategory::Romantic,
                _ => NetworkEdgeCategory::Social,
            };
            let relation_type = row
                .path_types
                .get(e_idx)
                .cloned()
                .unwrap_or_else(|| "connected".to_string());
            let label = row
                .path_labels
                .get(e_idx)
                .cloned()
                .unwrap_or_else(|| relation_type.clone());
            let how_we_met = row
                .path_how_we_met
                .get(e_idx)
                .filter(|s| !s.is_empty())
                .cloned();
            Some(PathEdge {
                category,
                relation_type,
                label,
                how_we_met,
            })
        };
        steps.push(PathStep {
            person: person.clone(),
            edge,
        });
    }

    Ok(ShortestPathResponse {
        found: true,
        degrees: Some(row.depth),
        steps,
    })
}

pub async fn get_graph_stats(pool: &PgPool, owner_id: Uuid) -> AppResult<GraphStatsResponse> {
    graph_db::fetch_graph_stats(pool, owner_id).await
}

fn parse_circle_ids(raw: Option<&str>) -> AppResult<HashSet<Uuid>> {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(HashSet::new());
    };
    let mut ids = HashSet::new();
    for part in s.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let id = Uuid::parse_str(trimmed).map_err(|_| {
            AppError::validation_field("circle_ids", "circle_ids must be valid UUIDs.")
        })?;
        ids.insert(id);
    }
    Ok(ids)
}

fn social_type_slug(t: SocialRelationType) -> &'static str {
    match t {
        SocialRelationType::Dating => "dating",
        SocialRelationType::ExPartner => "ex_partner",
        SocialRelationType::Friend => "friend",
        SocialRelationType::CloseFriend => "close_friend",
        SocialRelationType::BestFriend => "best_friend",
        SocialRelationType::Colleague => "colleague",
        SocialRelationType::Classmate => "classmate",
        SocialRelationType::Mentor => "mentor",
        SocialRelationType::Neighbor => "neighbor",
        SocialRelationType::Acquaintance => "acquaintance",
        SocialRelationType::IntroducedBy => "introduced_by",
        SocialRelationType::Custom => "custom",
    }
}

fn social_type_label(t: SocialRelationType) -> &'static str {
    match t {
        SocialRelationType::Dating => "Dating",
        SocialRelationType::ExPartner => "Ex-Partner",
        SocialRelationType::Friend => "Friend",
        SocialRelationType::CloseFriend => "Close Friend",
        SocialRelationType::BestFriend => "Best Friend",
        SocialRelationType::Colleague => "Colleague",
        SocialRelationType::Classmate => "Classmate",
        SocialRelationType::Mentor => "Mentor",
        SocialRelationType::Neighbor => "Neighbor",
        SocialRelationType::Acquaintance => "Acquaintance",
        SocialRelationType::IntroducedBy => "Introduced by",
        SocialRelationType::Custom => "Custom",
    }
}

fn union_type_slug(t: UnionType) -> &'static str {
    match t {
        UnionType::Marriage => "marriage",
        UnionType::Engaged => "engaged",
        UnionType::Partnership => "partnership",
        UnionType::Divorced => "divorced",
        UnionType::Separated => "separated",
        UnionType::Widowed => "widowed",
        UnionType::SingleParent => "single_parent",
        UnionType::Other => "other",
    }
}

fn union_type_label(t: UnionType) -> &'static str {
    match t {
        UnionType::Marriage => "Married",
        UnionType::Engaged => "Engaged",
        UnionType::Partnership => "Partner",
        UnionType::Divorced => "Divorced",
        UnionType::Separated => "Separated",
        UnionType::Widowed => "Widowed",
        UnionType::SingleParent => "Single parent",
        UnionType::Other => "Union",
    }
}
