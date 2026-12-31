-- SPDX-License-Identifier: Apache-2.0
-- How many of the engine's beats failed, one after another, to be read by the server's part
-- that answers requests, beside when the engine's lease runs out: an engine that has its
-- lease and whose beats fail renews it all the same.

-- The count of the failed beats, one after another, as the last renewal of the lease wrote
-- it, 0 where none failed: each renewal writes it with the lease's end, and a claim begins
-- it at 0. The release before this one renews and claims without naming the column, so it
-- has a default. The platform's database role writes it by what it holds on the whole table.
ALTER TABLE fleet ADD COLUMN failed_beats bigint NOT NULL DEFAULT 0;

-- The callers' database role reads this column too, and is granted no write of it. A run
-- that is not told the name is refused, and keeps nothing.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
BEGIN
    IF callers IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations grant the callers'' database role the read of how many of the engine''s beats failed, one after another, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT SELECT (failed_beats) ON fleet TO %I', callers);
END
$$;
