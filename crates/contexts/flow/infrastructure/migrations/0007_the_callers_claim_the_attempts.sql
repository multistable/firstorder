-- SPDX-License-Identifier: Apache-2.0
-- What the callers' database role may do with the attempts: a pool's call claims one that
-- waits for it, keeps which of its claims it listed, and keeps when each was last heard of.

-- It reads every attempt of its organisation, by the row rule that names it already, and
-- changes no more of one than the runner that claimed it, when its claim was last heard
-- of, and whether a call listed it: it offers none, stops none and removes none. A run
-- that is not told the name is refused, and keeps nothing.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
BEGIN
    IF callers IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations grant the callers'' database role what it does with the table of the attempts, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT SELECT, UPDATE (runner, heard_at, listed) ON attempts TO %I', callers);
END
$$;
