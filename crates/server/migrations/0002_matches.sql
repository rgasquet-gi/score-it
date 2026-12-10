-- Games played, their seats and the ratings they produce.

CREATE TABLE matches (
    id           UUID PRIMARY KEY,
    game_slug    TEXT NOT NULL,
    owner_id     UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    status       TEXT NOT NULL DEFAULT 'playing',
    -- Values entered for each round (score_core::RoundEntry), replayed by the engine.
    rounds       JSONB NOT NULL DEFAULT '[]',
    outcome      BOOLEAN,
    location     TEXT,
    started_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at  TIMESTAMPTZ,
    CONSTRAINT matches_status CHECK (status IN ('playing', 'finished', 'abandoned'))
);
CREATE INDEX matches_owner_idx ON matches (owner_id, started_at DESC);
CREATE INDEX matches_game_idx ON matches (game_slug);

-- One row per seat. A seat is either a registered user or a guest.
CREATE TABLE match_players (
    match_id    UUID NOT NULL REFERENCES matches (id) ON DELETE CASCADE,
    seat        SMALLINT NOT NULL,
    user_id     UUID REFERENCES users (id) ON DELETE SET NULL,
    guest_name  TEXT,
    team        SMALLINT,
    total       DOUBLE PRECISION NOT NULL DEFAULT 0,
    rank        INTEGER,
    is_winner   BOOLEAN NOT NULL DEFAULT FALSE,
    rating_delta INTEGER,
    PRIMARY KEY (match_id, seat),
    CONSTRAINT match_players_identity CHECK ((user_id IS NULL) <> (guest_name IS NULL))
);
CREATE INDEX match_players_user_idx ON match_players (user_id);

-- ELO per game, plus an overall rating stored under game_slug '*'.
CREATE TABLE ratings (
    user_id       UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    game_slug     TEXT NOT NULL,
    rating        INTEGER NOT NULL DEFAULT 1200,
    games_played  INTEGER NOT NULL DEFAULT 0,
    wins          INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (user_id, game_slug)
);
CREATE INDEX ratings_leaderboard_idx ON ratings (game_slug, rating DESC);
