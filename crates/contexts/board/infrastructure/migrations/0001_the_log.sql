-- SPDX-License-Identifier: Apache-2.0
-- The log and what is kept beside it: the boards, the cards, the head and the policies.
-- A number of the program that is unsigned is a `bigint` here, or an `integer` for a
-- `u16`, so that a column holds each value of its type, and the store refuses one past
-- the type's bound.

-- Each board that a policy named, with the number that its next card takes.
CREATE TABLE boards (
    id text PRIMARY KEY,
    next_number bigint NOT NULL
);

-- Each card, as far as a unit needs it before it reads the card's lines: its board and
-- number, and how many lines it has.
CREATE TABLE cards (
    id uuid PRIMARY KEY,
    board text NOT NULL REFERENCES boards (id),
    number bigint NOT NULL,
    revision bigint NOT NULL,
    UNIQUE (board, number)
);

-- The log's lines, each on a card. `body` is the text of the payload's JSON, as it was
-- written, and `at` the unit's time.
CREATE TABLE events (
    seq bigint PRIMARY KEY,
    card uuid NOT NULL REFERENCES cards (id),
    revision bigint NOT NULL,
    at timestamptz NOT NULL,
    actor uuid NOT NULL,
    via text NOT NULL,
    kind text NOT NULL,
    v integer NOT NULL,
    body text NOT NULL,
    policy bigint NOT NULL,
    cause bigint,
    UNIQUE (card, revision)
);

-- The `seq` of the log's last kept line, 0 while the log is empty: one row, which a unit
-- that writes lines holds until it finishes.
CREATE TABLE head (
    one boolean PRIMARY KEY DEFAULT true CHECK (one),
    seq bigint NOT NULL
);

INSERT INTO head (seq) VALUES (0);

-- Each policy kept, by its number, with the text of its files' JSON.
CREATE TABLE policies (
    number bigint PRIMARY KEY,
    files text NOT NULL
);
