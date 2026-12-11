-- SPDX-License-Identifier: Apache-2.0
-- GDPR: acceptance of the terms at sign-up, and activity tracking so that
-- inactive accounts can be deleted after the retention period.

-- When the user accepted the terms and declared the minimum age
-- (NULL for accounts created before this migration).
ALTER TABLE users ADD COLUMN terms_accepted_at TIMESTAMPTZ;

-- Last sign-in or visit, updated at most once a day.
ALTER TABLE users ADD COLUMN last_seen_at TIMESTAMPTZ NOT NULL DEFAULT now();

-- When the "your account will be deleted" e-mail was sent; cleared on the
-- next visit.
ALTER TABLE users ADD COLUMN inactivity_warned_at TIMESTAMPTZ;

CREATE INDEX users_last_seen_at ON users (last_seen_at);
