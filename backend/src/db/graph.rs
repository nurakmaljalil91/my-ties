use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    db::{people as people_db, unions as unions_db},
    error::AppResult,
    models::{
        graph::{GraphStatsResponse, PathScope},
        people::Person,
        unions::{UnionChildRecord, UnionRecord},
    },
};

pub struct FamilySubgraph {
    pub people: Vec<Person>,
    pub unions: Vec<UnionRecord>,
    pub union_children: Vec<UnionChildRecord>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ShortestPathRow {
    pub path_nodes: Vec<Uuid>,
    pub path_categories: Vec<String>,
    pub path_types: Vec<String>,
    pub path_labels: Vec<String>,
    pub path_how_we_met: Vec<String>,
    pub depth: i32,
}

/// Fetches the connected family subgraph around `root_person_id` traversing
/// `up_depth` ancestor generations, `down_depth` descendant generations,
/// plus partners and sibling branches of those generations.
pub async fn fetch_family_subgraph(
    pool: &PgPool,
    owner_id: Uuid,
    root_person_id: Uuid,
    up_depth: i32,
    down_depth: i32,
) -> AppResult<FamilySubgraph> {
    let person_ids = sqlx::query_scalar::<_, Uuid>(
        r#"
        WITH RECURSIVE
        parent_edges AS (
            SELECT u.partner_a_id AS parent_id, uc.child_id AS child_id
            FROM unions u
            JOIN union_children uc ON uc.union_id = u.id
            WHERE u.owner_id = $1
            UNION
            SELECT u.partner_b_id AS parent_id, uc.child_id AS child_id
            FROM unions u
            JOIN union_children uc ON uc.union_id = u.id
            WHERE u.owner_id = $1 AND u.partner_b_id IS NOT NULL
        ),
        ancestors(person_id, depth, visited) AS (
            SELECT $2::uuid, 0, ARRAY[$2::uuid]
            UNION ALL
            SELECT pe.parent_id, a.depth + 1, a.visited || pe.parent_id
            FROM ancestors a
            JOIN parent_edges pe ON pe.child_id = a.person_id
            WHERE a.depth < $3
              AND NOT (pe.parent_id = ANY(a.visited))
        ),
        lineage(person_id, depth, visited) AS (
            SELECT person_id, 0, ARRAY[person_id]
            FROM (SELECT DISTINCT person_id FROM ancestors) anc
            UNION ALL
            SELECT pe.child_id, l.depth + 1, l.visited || pe.child_id
            FROM lineage l
            JOIN parent_edges pe ON pe.parent_id = l.person_id
            WHERE l.depth < ($3 + $4)
              AND NOT (pe.child_id = ANY(l.visited))
        ),
        core_people AS (
            SELECT DISTINCT person_id FROM lineage
        ),
        with_partners AS (
            SELECT person_id FROM core_people
            UNION
            SELECT u.partner_b_id
            FROM unions u
            JOIN core_people cp ON cp.person_id = u.partner_a_id
            WHERE u.owner_id = $1 AND u.partner_b_id IS NOT NULL
            UNION
            SELECT u.partner_a_id
            FROM unions u
            JOIN core_people cp ON cp.person_id = u.partner_b_id
            WHERE u.owner_id = $1
        )
        SELECT DISTINCT person_id FROM with_partners
        "#,
    )
    .bind(owner_id)
    .bind(root_person_id)
    .bind(up_depth)
    .bind(down_depth)
    .fetch_all(pool)
    .await?;

    let people = people_db::list_people_by_ids(pool, owner_id, &person_ids).await?;

    let unions = sqlx::query_as::<_, UnionRecord>(
        r#"
        SELECT id, owner_id, partner_a_id, partner_b_id, union_type,
               start_date, end_date, notes, created_at, updated_at
        FROM unions
        WHERE owner_id = $1
          AND partner_a_id = ANY($2)
          AND (partner_b_id IS NULL OR partner_b_id = ANY($2))
        ORDER BY created_at ASC, id ASC
        "#,
    )
    .bind(owner_id)
    .bind(&person_ids)
    .fetch_all(pool)
    .await?;

    let union_ids: Vec<Uuid> = unions.iter().map(|u| u.id).collect();
    let all_children = unions_db::list_children_for_unions(pool, owner_id, &union_ids).await?;
    let person_set: std::collections::HashSet<Uuid> = person_ids.into_iter().collect();
    let union_children = all_children
        .into_iter()
        .filter(|uc| person_set.contains(&uc.child_id))
        .collect();

    Ok(FamilySubgraph {
        people,
        unions,
        union_children,
    })
}

/// Finds the shortest connection path between `from_id` and `to_id` within the
/// authenticated owner's graph using a PostgreSQL recursive CTE BFS.
pub async fn find_shortest_path(
    pool: &PgPool,
    owner_id: Uuid,
    from_id: Uuid,
    to_id: Uuid,
    scope: PathScope,
    max_depth: i32,
) -> AppResult<Option<ShortestPathRow>> {
    let include_family = !matches!(scope, PathScope::Social);
    let include_social = !matches!(scope, PathScope::Family);

    let row = sqlx::query_as::<_, ShortestPathRow>(
        r#"
        WITH RECURSIVE unified_edges AS (
            -- Partner edges (family)
            SELECT
                partner_a_id AS src,
                partner_b_id AS dst,
                'family'::text AS edge_category,
                union_type::text AS edge_type,
                union_type::text AS edge_label,
                ''::text AS how_we_met
            FROM unions
            WHERE $4::boolean AND owner_id = $1 AND partner_b_id IS NOT NULL
            UNION ALL
            SELECT
                partner_b_id,
                partner_a_id,
                'family'::text,
                union_type::text,
                union_type::text,
                ''::text
            FROM unions
            WHERE $4::boolean AND owner_id = $1 AND partner_b_id IS NOT NULL

            UNION ALL
            -- Parent <-> Child edges (partner A)
            SELECT
                u.partner_a_id,
                uc.child_id,
                'family'::text,
                'parent_of'::text,
                'parent of'::text,
                ''::text
            FROM unions u
            JOIN union_children uc ON uc.union_id = u.id
            WHERE $4::boolean AND u.owner_id = $1
            UNION ALL
            SELECT
                uc.child_id,
                u.partner_a_id,
                'family'::text,
                'child_of'::text,
                'child of'::text,
                ''::text
            FROM unions u
            JOIN union_children uc ON uc.union_id = u.id
            WHERE $4::boolean AND u.owner_id = $1

            UNION ALL
            -- Parent <-> Child edges (partner B)
            SELECT
                u.partner_b_id,
                uc.child_id,
                'family'::text,
                'parent_of'::text,
                'parent of'::text,
                ''::text
            FROM unions u
            JOIN union_children uc ON uc.union_id = u.id
            WHERE $4::boolean AND u.owner_id = $1 AND u.partner_b_id IS NOT NULL
            UNION ALL
            SELECT
                uc.child_id,
                u.partner_b_id,
                'family'::text,
                'child_of'::text,
                'child of'::text,
                ''::text
            FROM unions u
            JOIN union_children uc ON uc.union_id = u.id
            WHERE $4::boolean AND u.owner_id = $1 AND u.partner_b_id IS NOT NULL

            UNION ALL
            -- Social & romantic relationships (bidirectional traversal)
            SELECT
                person_a_id,
                person_b_id,
                CASE
                    WHEN relation_type IN ('dating', 'ex_partner') THEN 'romantic'
                    ELSE 'social'
                END::text,
                relation_type::text,
                COALESCE(NULLIF(custom_label, ''), relation_type::text),
                COALESCE(how_we_met, '')
            FROM relationships
            WHERE $5::boolean AND owner_id = $1
            UNION ALL
            SELECT
                person_b_id,
                person_a_id,
                CASE
                    WHEN relation_type IN ('dating', 'ex_partner') THEN 'romantic'
                    ELSE 'social'
                END::text,
                relation_type::text,
                COALESCE(NULLIF(custom_label, ''), relation_type::text),
                COALESCE(how_we_met, '')
            FROM relationships
            WHERE $5::boolean AND owner_id = $1
        ),
        bfs AS (
            SELECT
                $2::uuid AS node_id,
                ARRAY[$2::uuid] AS path_nodes,
                ARRAY[]::text[] AS path_categories,
                ARRAY[]::text[] AS path_types,
                ARRAY[]::text[] AS path_labels,
                ARRAY[]::text[] AS path_how_we_met,
                0 AS depth
            UNION ALL
            SELECT
                e.dst,
                b.path_nodes || e.dst,
                b.path_categories || e.edge_category,
                b.path_types || e.edge_type,
                b.path_labels || e.edge_label,
                b.path_how_we_met || e.how_we_met,
                b.depth + 1
            FROM bfs b
            JOIN unified_edges e ON e.src = b.node_id
            WHERE NOT (e.dst = ANY(b.path_nodes))
              AND b.depth < $6
        )
        SELECT
            path_nodes,
            path_categories,
            path_types,
            path_labels,
            path_how_we_met,
            depth
        FROM bfs
        WHERE node_id = $3::uuid
        ORDER BY depth ASC
        LIMIT 1
        "#,
    )
    .bind(owner_id)
    .bind(from_id)
    .bind(to_id)
    .bind(include_family)
    .bind(include_social)
    .bind(max_depth)
    .fetch_optional(pool)
    .await?;

    Ok(row)
}

#[derive(Debug, FromRow)]
struct StatsRow {
    total_people: i64,
    living_people: i64,
    deceased_people: i64,
    total_unions: i64,
    total_relationships: i64,
    dating_relationships: i64,
    total_circles: i64,
}

pub async fn fetch_graph_stats(pool: &PgPool, owner_id: Uuid) -> AppResult<GraphStatsResponse> {
    let row = sqlx::query_as::<_, StatsRow>(
        r#"
        SELECT
            (SELECT COUNT(*) FROM people WHERE owner_id = $1) AS total_people,
            (SELECT COUNT(*) FROM people WHERE owner_id = $1 AND is_living = TRUE) AS living_people,
            (SELECT COUNT(*) FROM people WHERE owner_id = $1 AND is_living = FALSE) AS deceased_people,
            (SELECT COUNT(*) FROM unions WHERE owner_id = $1) AS total_unions,
            (SELECT COUNT(*) FROM relationships WHERE owner_id = $1) AS total_relationships,
            (SELECT COUNT(*) FROM relationships WHERE owner_id = $1 AND relation_type = 'dating') AS dating_relationships,
            (SELECT COUNT(*) FROM circles WHERE owner_id = $1) AS total_circles
        "#,
    )
    .bind(owner_id)
    .fetch_one(pool)
    .await?;

    Ok(GraphStatsResponse {
        total_people: row.total_people,
        living_people: row.living_people,
        deceased_people: row.deceased_people,
        total_unions: row.total_unions,
        total_relationships: row.total_relationships,
        dating_relationships: row.dating_relationships,
        total_circles: row.total_circles,
    })
}
