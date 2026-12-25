-- SPDX-License-Identifier: Apache-2.0
-- The engine's place and the cards' due times, each kept by its organisation: the
-- organisation first in every key, and a place for each organisation. The lease stays in
-- the fleet's one row, which no organisation owns.

-- The engine's place in each organisation's log: the `seq` of the last line of that log
-- that the engine followed. An organisation with no row stands at 0, and the unit that
-- first moves its place makes its row, under the row's lock, as it moves one that is
-- there. Every program before this one follows one organisation's log, `local`'s, and
-- keeps its place in the fleet's row, so that place is `local`'s, where it is past 0.
-- No program writes a row of this table that names no organisation, so the column takes
-- no default: a statement that names none fails.
CREATE TABLE places (
    org text COLLATE "C" NOT NULL PRIMARY KEY,
    followed bigint NOT NULL
);

INSERT INTO places (org, followed) SELECT 'local', followed FROM fleet WHERE followed > 0;

-- The fleet's place stays, and this program neither reads it nor moves it: the release
-- before this one reads it, and a migration of a later release drops it.

-- Each row of `runs` is its organisation's. Every program before this one serves one
-- organisation, `local`, so each row that one of them kept is `local`'s. A later release
-- drops the default.
ALTER TABLE runs ADD COLUMN org text COLLATE "C" NOT NULL DEFAULT 'local';

-- The organisation comes first in the key and in the due index, so that one card's id
-- may be due in each of two organisations, each at its own time, and the cards due are
-- read within one organisation. The release before this one keeps a due time by the key
-- that this replaces, so it no longer keeps one on a database that this one migrated.
ALTER TABLE runs
    DROP CONSTRAINT runs_pkey,
    ADD CONSTRAINT runs_pkey PRIMARY KEY (org, card);

DROP INDEX runs_due;

-- An organisation's cards due by a time, the earliest first and then by id.
CREATE INDEX runs_due ON runs (org, due_at, card) WHERE due_at IS NOT NULL;
