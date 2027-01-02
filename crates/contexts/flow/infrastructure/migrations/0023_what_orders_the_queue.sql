-- SPDX-License-Identifier: Apache-2.0
-- What the offers that wait for a pool are ordered by, and the right of the platform's
-- database role to write a card's priority anew while its offer waits.

-- The card's priority as the board counts them, from 1, the most urgent, to 4, and 0 where
-- nobody said one; and when the card's turn asked, which an offer written anew, and a turn
-- begun again after a stop that came before any claim, keep. The release before this one
-- writes neither, and its engines may still work while this runs and after it: what they leave
-- is an offer of no priority, which is read as asked when it was offered. So no row is written
-- here. The row of a claimed attempt keeps both as they were, and nothing reads them.
ALTER TABLE attempts
    ADD COLUMN priority smallint NOT NULL DEFAULT 0 CHECK (priority BETWEEN 0 AND 4),
    ADD COLUMN asked_at timestamptz;

-- The platform's database role, which runs the engine, writes both as it offers an attempt, by
-- what it holds on the whole table, and the priority again where it changes before any claim;
-- when the turn asked never changes. The callers' reads both by what it holds on the whole
-- table. A run that is not told the name is refused, and keeps nothing.
DO $$
DECLARE
    platform text := nullif(current_setting('firstorder.platform', true), '');
BEGIN
    IF platform IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations grant the platform''s database role the write of the priority of a card whose offer waits, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT UPDATE (priority) ON attempts TO %I', platform);
END
$$;
