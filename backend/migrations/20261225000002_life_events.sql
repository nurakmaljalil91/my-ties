-- Phase 3: Life events and event participants for per-person timelines
-- Matches docs/database-schema.md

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

CREATE INDEX idx_life_events_owner_date
    ON life_events (owner_id, event_date DESC NULLS LAST, created_at DESC);

CREATE TRIGGER trg_life_events_updated_at
    BEFORE UPDATE ON life_events
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE life_event_participants (
    event_id  UUID NOT NULL REFERENCES life_events(id) ON DELETE CASCADE,
    person_id UUID NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    role      TEXT,

    PRIMARY KEY (event_id, person_id)
);

CREATE INDEX idx_life_event_participants_person
    ON life_event_participants (person_id);
