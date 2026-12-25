# Database Schema Design

**Database**: PostgreSQL 16  
**Migrations**: Managed via `sqlx migrate` in `backend/migrations/`  
**Primary Keys**: UUIDv7 generated in application code (`uuid::Uuid::now_v7()`) for chronological B-tree locality, with `DEFAULT gen_random_uuid()` as a database fallback.

---

## Entity-Relationship Diagram

```mermaid
erDiagram
    users ||--o{ people : owns
    users ||--o{ unions : owns
    users ||--o{ relationships : owns
    users ||--o{ circles : owns
    users ||--o{ life_events : owns

    people ||--o{ unions : "partner_a"
    people ||--o{ unions : "partner_b (optional)"
    unions ||--o{ union_children : has
    people ||--o{ union_children : "child"

    people ||--o{ relationships : "person_a"
    people ||--o{ relationships : "person_b"

    people ||--o{ person_circles : belongs_to
    circles ||--o{ person_circles : contains

    life_events ||--o{ life_event_participants : involves
    people ||--o{ life_event_participants : attends
```

---

## Key Modeling Decisions

### Why `unions` + `union_children` for Family Trees?
Modeling families using only raw `parent_of` edges breaks down quickly in UI layouts and real-world genealogy (remarriages, divorces, half-siblings, single parents, adopted children).

Instead, My Ties models family structure with two tables:
1. **`unions`**: Represents a partnership/family unit (`partner_a_id`, optional `partner_b_id`, `union_type`, dates).
   - A married or unmarried couple has both `partner_a_id` and `partner_b_id`.
   - A single parent (or unknown second parent) simply has `partner_b_id IS NULL`.
   - A person who remarries participates in multiple `unions`, keeping children from each partnership clearly grouped.
2. **`union_children`**: Links a child (`child_id`) to a `union_id` with a `relationship_kind` (`biological`, `adopted`, `step`, `foster`, `guardian`).

This mirrors the proven GEDCOM `FAM` / `INDI` model and translates 1:1 into clean generational junction nodes in `@xyflow/react` + `elkjs`.

### Why a Separate `relationships` Table for Social Connections?
Social and romantic ties (`friend`, `dating` for boyfriend/girlfriend, `ex_partner`, `colleague`, `classmate`, `mentor`, `introduced_by`, etc.) are non-hierarchical and carry distinct metadata (`closeness`, `how_we_met`, `since_date`, `end_date`, optional directionality). Separating them from `unions` keeps family tree queries fast and unambiguous while allowing **any two people** (even a cousin who is also a co-founder, or a friend's girlfriend/boyfriend) to hold social/romantic ties without polluting generational family-tree units. When a couple gets engaged, marries, or has children together, they can be modeled as a `union` in the family tree.

### Undirected vs. Directed Social Relationships
- **Undirected** (`is_directed = false`, e.g., `friend`, `dating`, `ex_partner`, `colleague`, `classmate`): Stored canonically with `person_a_id < person_b_id` so `(A, B)` and `(B, A)` can never be duplicated. For `dating` / `ex_partner`, a single undirected edge avoids duplicating `boyfriend`/`girlfriend` rows—the UI displays **Boyfriend**, **Girlfriend**, or **Partner** contextually from the other person's `gender` (or a gender-neutral label when unset).
- **Directed** (`is_directed = true`, e.g., `mentor` where `A` mentors `B`, or `introduced_by` where `A` was introduced by `B`): Direction is preserved as `person_a_id -> person_b_id`.

### Partial Dates (`birth_date_precision`, `death_date_precision`)
Genealogy often involves incomplete birth or death dates (e.g., "born in 1948", "died March 2012", or "circa 1920"). Storing `birth_date` and `death_date` as `DATE` alongside matching `precision` enums (`exact`, `month`, `year`, `approximate`, `unknown`) allows chronological sorting while displaying accurate labels in the UI.

- When `death_date` is set, `is_living` must be `FALSE`. A deceased person may still have `death_date IS NULL` (when the date is unknown) with `is_living = FALSE`.
- When both `birth_date` and `death_date` are provided, `death_date >= birth_date` is enforced.

---

## PostgreSQL DDL Specification

### Enums

```sql
CREATE TYPE date_precision AS ENUM (
    'exact',
    'month',
    'year',
    'approximate',
    'unknown'
);

CREATE TYPE union_type AS ENUM (
    'marriage',
    'engaged',
    'partnership',
    'divorced',
    'separated',
    'widowed',
    'single_parent',
    'other'
);

CREATE TYPE child_relationship_kind AS ENUM (
    'biological',
    'adopted',
    'step',
    'foster',
    'guardian'
);

CREATE TYPE social_relation_type AS ENUM (
    'dating',        -- boyfriend / girlfriend / romantic partner
    'ex_partner',    -- ex-boyfriend / ex-girlfriend / ex-partner
    'friend',
    'close_friend',
    'best_friend',
    'colleague',
    'classmate',
    'mentor',
    'neighbor',
    'acquaintance',
    'introduced_by',
    'custom'
);
```

### 1. `users`
Application accounts. Sessions are managed in a dedicated table created by `tower-sessions-sqlx-store`.

```sql
CREATE TABLE users (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email         TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    display_name  TEXT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

### 2. `people`
Every individual in a user's graph (family members, friends, and the user themselves).

```sql
CREATE TABLE people (
    id                   UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id             UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    first_name           TEXT NOT NULL,
    last_name            TEXT,
    nickname             TEXT,
    gender               TEXT,
    birth_date           DATE,
    birth_date_precision date_precision NOT NULL DEFAULT 'unknown',
    death_date           DATE,
    death_date_precision date_precision NOT NULL DEFAULT 'unknown',
    is_living            BOOLEAN NOT NULL DEFAULT TRUE,
    is_self              BOOLEAN NOT NULL DEFAULT FALSE,
    avatar_url           TEXT,
    location             TEXT,
    occupation           TEXT,
    bio                  TEXT,
    contact_info         JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_people_death_after_birth
        CHECK (birth_date IS NULL OR death_date IS NULL OR death_date >= birth_date),
    CONSTRAINT chk_people_living_no_death_date
        CHECK (NOT (is_living = TRUE AND death_date IS NOT NULL))
);

-- At most one "self" anchor person per user
CREATE UNIQUE INDEX idx_people_one_self_per_owner
    ON people (owner_id)
    WHERE is_self = TRUE;

CREATE INDEX idx_people_owner_name
    ON people (owner_id, lower(first_name), lower(coalesce(last_name, '')));
```

`contact_info` JSONB shape (validated in Rust DTOs):
```json
{
  "email": "alex@example.com",
  "phone": "+60...",
  "social": {
    "instagram": "@alex",
    "linkedin": "https://linkedin.com/in/alex"
  }
}
```

### 3. `unions` & `union_children`
Family partnerships and parent-to-child links.

```sql
CREATE TABLE unions (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    partner_a_id UUID NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    partner_b_id UUID REFERENCES people(id) ON DELETE CASCADE,
    union_type   union_type NOT NULL DEFAULT 'marriage',
    start_date   DATE,
    end_date     DATE,
    notes        TEXT,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_unions_distinct_partners
        CHECK (partner_b_id IS NULL OR partner_a_id <> partner_b_id),
    -- Canonical ordering when both partners are present
    CONSTRAINT chk_unions_canonical_order
        CHECK (partner_b_id IS NULL OR partner_a_id < partner_b_id)
);

CREATE INDEX idx_unions_owner ON unions (owner_id);
CREATE INDEX idx_unions_partner_a ON unions (partner_a_id);
CREATE INDEX idx_unions_partner_b ON unions (partner_b_id) WHERE partner_b_id IS NOT NULL;

CREATE TABLE union_children (
    union_id          UUID NOT NULL REFERENCES unions(id) ON DELETE CASCADE,
    child_id          UUID NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    relationship_kind child_relationship_kind NOT NULL DEFAULT 'biological',
    birth_order       SMALLINT,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),

    PRIMARY KEY (union_id, child_id)
);

CREATE INDEX idx_union_children_child ON union_children (child_id);
```

> **Service-layer invariants**:
> - Both partners and all children in a union must belong to the same `owner_id`.
> - A child cannot be one of the partners in the same union, nor can adding a child create a biological ancestry cycle (validated before insert).

### 4. `relationships`
Non-family (social) connections between any two people.

```sql
CREATE TABLE relationships (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id      UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    person_a_id   UUID NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    person_b_id   UUID NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    relation_type social_relation_type NOT NULL DEFAULT 'friend',
    custom_label  TEXT,
    is_directed   BOOLEAN NOT NULL DEFAULT FALSE,
    closeness     SMALLINT CHECK (closeness BETWEEN 1 AND 5),
    how_we_met    TEXT,
    since_date    DATE,
    end_date      DATE,
    notes         TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_relationships_no_self_loop
        CHECK (person_a_id <> person_b_id),
    CONSTRAINT chk_relationships_undirected_canonical
        CHECK (is_directed = TRUE OR person_a_id < person_b_id),
    CONSTRAINT chk_relationships_custom_label
        CHECK (relation_type <> 'custom' OR (custom_label IS NOT NULL AND length(trim(custom_label)) > 0)),
    CONSTRAINT chk_relationships_end_after_since
        CHECK (since_date IS NULL OR end_date IS NULL OR end_date >= since_date)
);

CREATE UNIQUE INDEX idx_relationships_unique_pair_type
    ON relationships (owner_id, person_a_id, person_b_id, relation_type, coalesce(custom_label, ''));

CREATE INDEX idx_relationships_owner ON relationships (owner_id);
CREATE INDEX idx_relationships_person_a ON relationships (person_a_id);
CREATE INDEX idx_relationships_person_b ON relationships (person_b_id);
```

### 5. `circles` & `person_circles`
Custom groups/clusters for filtering and color-coding the graph (e.g., "High School", "Work", "Maternal Side", "Running Club").

```sql
CREATE TABLE circles (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    description TEXT,
    color       TEXT NOT NULL DEFAULT '#6366f1',
    icon        TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),

    UNIQUE (owner_id, name)
);

CREATE TABLE person_circles (
    person_id UUID NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    circle_id UUID NOT NULL REFERENCES circles(id) ON DELETE CASCADE,
    role      TEXT,
    joined_at DATE,

    PRIMARY KEY (person_id, circle_id)
);

CREATE INDEX idx_person_circles_circle ON person_circles (circle_id);
```

### 6. `life_events` & `life_event_participants` *(Phase 3)*
Shared memories, milestones, and timeline entries (weddings, trips, reunions, graduations).

```sql
CREATE TABLE life_events (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title       TEXT NOT NULL,
    event_type  TEXT NOT NULL DEFAULT 'milestone',
    event_date  DATE,
    location    TEXT,
    notes       TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE life_event_participants (
    event_id  UUID NOT NULL REFERENCES life_events(id) ON DELETE CASCADE,
    person_id UUID NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    role      TEXT,

    PRIMARY KEY (event_id, person_id)
);
```

---

## Core Graph Queries (Recursive CTE Examples)

### 1. Shortest Connection Path ("How am I connected to X?")
Combines family edges (parent/child, partner) and social edges into one undirected adjacency view and runs BFS up to a configurable max depth (e.g., 8 hops):

```sql
WITH RECURSIVE unified_edges AS (
    -- Partner edges
    SELECT partner_a_id AS src, partner_b_id AS dst, 'partner'::text AS edge_kind, id AS edge_id
    FROM unions WHERE owner_id = $1 AND partner_b_id IS NOT NULL
    UNION ALL
    SELECT partner_b_id, partner_a_id, 'partner', id
    FROM unions WHERE owner_id = $1 AND partner_b_id IS NOT NULL

    UNION ALL
    -- Parent <-> Child edges (partner A)
    SELECT u.partner_a_id, uc.child_id, 'parent_of', u.id
    FROM unions u JOIN union_children uc ON uc.union_id = u.id
    WHERE u.owner_id = $1
    UNION ALL
    SELECT uc.child_id, u.partner_a_id, 'child_of', u.id
    FROM unions u JOIN union_children uc ON uc.union_id = u.id
    WHERE u.owner_id = $1

    UNION ALL
    -- Parent <-> Child edges (partner B)
    SELECT u.partner_b_id, uc.child_id, 'parent_of', u.id
    FROM unions u JOIN union_children uc ON uc.union_id = u.id
    WHERE u.owner_id = $1 AND u.partner_b_id IS NOT NULL
    UNION ALL
    SELECT uc.child_id, u.partner_b_id, 'child_of', u.id
    FROM unions u JOIN union_children uc ON uc.union_id = u.id
    WHERE u.owner_id = $1 AND u.partner_b_id IS NOT NULL

    UNION ALL
    -- Social relationships (bidirectional traversal)
    SELECT person_a_id, person_b_id, relation_type::text, id
    FROM relationships WHERE owner_id = $1
    UNION ALL
    SELECT person_b_id, person_a_id, relation_type::text, id
    FROM relationships WHERE owner_id = $1
),
bfs AS (
    SELECT
        $2::uuid AS node_id,
        ARRAY[$2::uuid] AS path_nodes,
        ARRAY[]::text[] AS path_edges,
        0 AS depth
    UNION ALL
    SELECT
        e.dst,
        b.path_nodes || e.dst,
        b.path_edges || e.edge_kind,
        b.depth + 1
    FROM bfs b
    JOIN unified_edges e ON e.src = b.node_id
    WHERE NOT (e.dst = ANY(b.path_nodes))
      AND b.depth < 8
)
SELECT path_nodes, path_edges, depth
FROM bfs
WHERE node_id = $3::uuid
ORDER BY depth ASC
LIMIT 1;
```

### 2. Multi-Generation Ancestry / Descendant Subgraph
For large family trees, the API can traverse upward (`up_depth`) and downward (`down_depth`) from a chosen `root_person_id` using two recursive CTEs on `unions` + `union_children`, then return all matching people, their unions, and their children in one response payload.
