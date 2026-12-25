-- Phase 4: Scoped read-only share links and family branch contribution suggestions

CREATE TYPE share_scope AS ENUM (
    'family_branch',
    'circle'
);

CREATE TYPE contribution_status AS ENUM (
    'pending',
    'approved',
    'dismissed'
);

CREATE TABLE share_links (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id            UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token               TEXT NOT NULL UNIQUE,
    title               TEXT NOT NULL,
    scope               share_scope NOT NULL,
    root_person_id      UUID REFERENCES people(id) ON DELETE CASCADE,
    circle_id           UUID REFERENCES circles(id) ON DELETE CASCADE,
    up_depth            SMALLINT NOT NULL DEFAULT 4 CHECK (up_depth BETWEEN 0 AND 10),
    down_depth          SMALLINT NOT NULL DEFAULT 4 CHECK (down_depth BETWEEN 0 AND 10),
    include_dates       BOOLEAN NOT NULL DEFAULT TRUE,
    allow_contributions BOOLEAN NOT NULL DEFAULT FALSE,
    expires_at          TIMESTAMPTZ,
    revoked_at          TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_share_links_scope_target CHECK (
        (scope = 'family_branch' AND root_person_id IS NOT NULL AND circle_id IS NULL)
        OR (scope = 'circle' AND circle_id IS NOT NULL AND root_person_id IS NULL)
    )
);

CREATE INDEX idx_share_links_owner ON share_links (owner_id);
CREATE INDEX idx_share_links_token ON share_links (token) WHERE revoked_at IS NULL;

CREATE TRIGGER trg_share_links_updated_at
    BEFORE UPDATE ON share_links
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE share_contributions (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    share_link_id       UUID NOT NULL REFERENCES share_links(id) ON DELETE CASCADE,
    owner_id            UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    contributor_name    TEXT NOT NULL,
    target_person_id    UUID REFERENCES people(id) ON DELETE SET NULL,
    relation            TEXT,
    proposed_first_name TEXT,
    proposed_last_name  TEXT,
    proposed_birth_date DATE,
    proposed_death_date DATE,
    note                TEXT NOT NULL,
    status              contribution_status NOT NULL DEFAULT 'pending',
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_share_contributions_share ON share_contributions (share_link_id, status);
CREATE INDEX idx_share_contributions_owner ON share_contributions (owner_id, status);

CREATE TRIGGER trg_share_contributions_updated_at
    BEFORE UPDATE ON share_contributions
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
