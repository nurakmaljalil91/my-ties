-- Initial PostgreSQL schema for My Ties (Phase 0)
-- Matches docs/database-schema.md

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
    'dating',
    'ex_partner',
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

CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TABLE users (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email         TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    display_name  TEXT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TRIGGER trg_users_updated_at
    BEFORE UPDATE ON users
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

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

CREATE UNIQUE INDEX idx_people_one_self_per_owner
    ON people (owner_id)
    WHERE is_self = TRUE;

CREATE INDEX idx_people_owner_name
    ON people (owner_id, lower(first_name), lower(coalesce(last_name, '')));

CREATE TRIGGER trg_people_updated_at
    BEFORE UPDATE ON people
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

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
    CONSTRAINT chk_unions_canonical_order
        CHECK (partner_b_id IS NULL OR partner_a_id < partner_b_id)
);

CREATE INDEX idx_unions_owner ON unions (owner_id);
CREATE INDEX idx_unions_partner_a ON unions (partner_a_id);
CREATE INDEX idx_unions_partner_b ON unions (partner_b_id) WHERE partner_b_id IS NOT NULL;

CREATE TRIGGER trg_unions_updated_at
    BEFORE UPDATE ON unions
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE union_children (
    union_id          UUID NOT NULL REFERENCES unions(id) ON DELETE CASCADE,
    child_id          UUID NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    relationship_kind child_relationship_kind NOT NULL DEFAULT 'biological',
    birth_order       SMALLINT,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),

    PRIMARY KEY (union_id, child_id)
);

CREATE INDEX idx_union_children_child ON union_children (child_id);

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

CREATE TRIGGER trg_relationships_updated_at
    BEFORE UPDATE ON relationships
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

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

CREATE TRIGGER trg_circles_updated_at
    BEFORE UPDATE ON circles
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE person_circles (
    person_id UUID NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    circle_id UUID NOT NULL REFERENCES circles(id) ON DELETE CASCADE,
    role      TEXT,
    joined_at DATE,

    PRIMARY KEY (person_id, circle_id)
);

CREATE INDEX idx_person_circles_circle ON person_circles (circle_id);
