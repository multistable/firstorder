-- SPDX-License-Identifier: Apache-2.0
-- The engine's lease, its place in the feed and each card's due time. No column names a
-- table of the board's: each context's rows are its own, and either history may run first.
-- A number of the program is a `bigint` here, so that a column holds each value that the
-- store writes.

-- The row that every engine of the install shares: the last lease's number, 0 while none
-- has been taken; when it runs out, before every time while none has been taken; and the
-- `seq` of the last line (of the log) that the engine followed, 0 while it has followed
-- none. A unit that holds the lease locks it until it finishes.
CREATE TABLE fleet (
    one boolean PRIMARY KEY DEFAULT true CHECK (one),
    engine bigint NOT NULL,
    until timestamptz NOT NULL,
    followed bigint NOT NULL
);

INSERT INTO fleet (engine, until, followed) VALUES (0, '-infinity', 0);

-- Each card that the engine has made due, with when it is next due, null where it is due
-- at no time.
CREATE TABLE runs (
    card uuid PRIMARY KEY,
    due_at timestamptz
);

-- The cards due by a time, the earliest first and then by id.
CREATE INDEX runs_due ON runs (due_at, card) WHERE due_at IS NOT NULL;
