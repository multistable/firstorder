-- SPDX-License-Identifier: Apache-2.0
-- What the engine keeps of an arrival that it keeps failing to take, and of a claim that
-- lapsed.

-- The number of the arrival that the engine last failed to take from the organisation's
-- inbox, and how often it has failed that one: each 0 while it has failed none. Another
-- arrival's failure begins the count again, so one pair is enough: the engine takes an
-- organisation's arrivals one after another. The release before this one makes a place
-- without naming the columns, so each has a default. The platform's database role writes
-- both by what it holds on the whole table, and the callers' reads neither.
ALTER TABLE places
    ADD COLUMN failing bigint NOT NULL DEFAULT 0,
    ADD COLUMN failures integer NOT NULL DEFAULT 0;

-- The platform's database role writes when a claim lapsed, which asks its attempt to go, as
-- it writes since when an attempt is stopped. A run that is not told the name is refused,
-- and keeps nothing.
DO $$
DECLARE
    platform text := nullif(current_setting('firstorder.platform', true), '');
BEGIN
    IF platform IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations grant the platform''s database role the write of when a claim lapsed, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT UPDATE (lapsed_at) ON attempts TO %I', platform);
END
$$;
