-- SPDX-License-Identifier: Apache-2.0
-- The actors and the tokens of ours that access keeps.

-- Each actor that access knows, by their address as access's type writes it, in lower
-- case: an address is one actor, and keeps the first id that was given for it.
CREATE TABLE actors (
    id uuid PRIMARY KEY,
    email text NOT NULL UNIQUE
);

-- Each token of ours, by its hash alone, the sha256 of its text: what the table holds
-- signs nobody in. `made` is the time of the unit that kept it, and `ends` as long after
-- it as its kind lasts. `kind` is a kind's word, of the kinds that the program knows.
CREATE TABLE tokens (
    hash bytea PRIMARY KEY CHECK (length(hash) = 32),
    actor uuid NOT NULL REFERENCES actors (id),
    kind text NOT NULL CHECK (kind IN ('laptop')),
    made timestamptz NOT NULL,
    ends timestamptz NOT NULL CHECK (ends > made)
);

-- Whether an actor holds a token that has not ended.
CREATE INDEX tokens_actor ON tokens (actor, ends);
