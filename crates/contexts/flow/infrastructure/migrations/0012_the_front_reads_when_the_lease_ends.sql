-- SPDX-License-Identifier: Apache-2.0
-- When the engine's lease runs out, to be read by the server's part that answers requests,
-- which says there how the engine stands. Nothing reaches the engine, so nothing can ask it.

-- The callers' database role reads one column of the fleet's row, `until`, and no other: not
-- the number of the lease, and not what the row had for the log. It is granted no write, so it
-- can take no lock of the row either. The row is no organisation's, and carries no row rule. A
-- run that is not told the name is refused, and keeps nothing.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
BEGIN
    IF callers IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations grant the callers'' database role the read of when the engine''s lease runs out, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT SELECT (until) ON fleet TO %I', callers);
END
$$;
