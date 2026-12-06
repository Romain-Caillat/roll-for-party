-- The platform core: accounts, evenings, game sessions, results, TV screens
-- and live topic versions. Docs: docs/platform/server/realtime-sessions.md,
-- docs/platform/server/evenings-and-scores.md, docs/platform/client/tv-view.md.

-- One row per NetBird user, keyed by the email nb-gate sends in X-NB-User.
CREATE TABLE accounts (
    id           UUID PRIMARY KEY,
    email        TEXT NOT NULL UNIQUE,
    netbird_name TEXT NOT NULL,
    display_name TEXT NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TRIGGER accounts_set_updated_at
    BEFORE UPDATE ON accounts FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- An evening groups several games; players join it once.
CREATE TABLE evenings (
    id         UUID PRIMARY KEY,
    code       TEXT NOT NULL,
    host_id    UUID NOT NULL REFERENCES accounts (id),
    ended_at   TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
-- A code is reused only once its evening has ended.
CREATE UNIQUE INDEX evenings_open_code ON evenings (code) WHERE ended_at IS NULL;

CREATE TABLE evening_members (
    evening_id UUID NOT NULL REFERENCES evenings (id) ON DELETE CASCADE,
    account_id UUID NOT NULL REFERENCES accounts (id),
    joined_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    left_at    TIMESTAMPTZ,
    PRIMARY KEY (evening_id, account_id)
);

-- One game being played, alone or inside an evening.
CREATE TABLE sessions (
    id         UUID PRIMARY KEY,
    code       TEXT NOT NULL,
    game_id    TEXT NOT NULL,
    evening_id UUID REFERENCES evenings (id),
    host_id    UUID NOT NULL REFERENCES accounts (id),
    status     TEXT NOT NULL DEFAULT 'lobby' CHECK (status IN ('lobby', 'playing', 'ended')),
    settings   JSONB NOT NULL DEFAULT 'null',
    state      JSONB,
    -- Set on a rematch: the session the players moved on to.
    next_code  TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX sessions_open_code ON sessions (code) WHERE status <> 'ended';
CREATE INDEX sessions_evening ON sessions (evening_id);

-- The game the evening is playing now; members are pulled into it.
ALTER TABLE evenings ADD COLUMN current_session_id UUID REFERENCES sessions (id);
CREATE TRIGGER sessions_set_updated_at
    BEFORE UPDATE ON sessions FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Seated players, in seat order. Evening members watching are not here.
CREATE TABLE session_players (
    session_id UUID NOT NULL REFERENCES sessions (id) ON DELETE CASCADE,
    account_id UUID NOT NULL REFERENCES accounts (id),
    seat       INT NOT NULL,
    joined_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (session_id, account_id),
    UNIQUE (session_id, seat)
);

-- What a finished game reported, written once. Points are derived from
-- `ranking`, never stored, so the scale can change without a migration.
CREATE TABLE game_results (
    session_id UUID PRIMARY KEY REFERENCES sessions (id),
    game_id    TEXT NOT NULL,
    evening_id UUID REFERENCES evenings (id),
    ranking    JSONB NOT NULL,
    scores     JSONB NOT NULL,
    stats      JSONB NOT NULL,
    ended_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX game_results_evening ON game_results (evening_id);

-- A TV paired with one evening. Only the hash of its token is stored.
CREATE TABLE screens (
    token_hash TEXT PRIMARY KEY,
    evening_id UUID NOT NULL REFERENCES evenings (id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Live signals: each write bumps its topic and notifies `rfp_live` in the
-- same transaction, so a signal leaves only when the write commits.
CREATE TABLE live_versions (
    topic   TEXT PRIMARY KEY,
    version BIGINT NOT NULL
);
