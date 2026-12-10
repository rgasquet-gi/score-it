-- Friends, game collections, badges and catalog feedback.

CREATE TABLE friendships (
    requester_id  UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    addressee_id  UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    status        TEXT NOT NULL DEFAULT 'pending',
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (requester_id, addressee_id),
    CONSTRAINT friendships_not_self CHECK (requester_id <> addressee_id),
    CONSTRAINT friendships_status CHECK (status IN ('pending', 'accepted'))
);
CREATE INDEX friendships_addressee_idx ON friendships (addressee_id);

-- kind: favorite, owned or wishlist.
CREATE TABLE collections (
    user_id    UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    game_slug  TEXT NOT NULL,
    kind       TEXT NOT NULL,
    added_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, game_slug, kind),
    CONSTRAINT collections_kind CHECK (kind IN ('favorite', 'owned', 'wishlist'))
);

CREATE TABLE user_badges (
    user_id     UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    badge       TEXT NOT NULL,
    earned_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, badge)
);

-- Searches that found no game: tells the team which games to add next.
CREATE TABLE missing_game_searches (
    query       TEXT PRIMARY KEY,
    count       INTEGER NOT NULL DEFAULT 1,
    last_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);
