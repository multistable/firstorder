-- SPDX-License-Identifier: Apache-2.0
-- How many turns of each kind of session a pool runs at once, to be read by the engine, which
-- begins no turn of an investigation for a consult where the pool that its offer would go to has
-- no slot for one: no claim would ever take it.

-- The platform's database role reads one more column of a pool, beside its organisation, its id
-- and the order in which pools were made: its slots. It reads no other, not what a pool proves
-- itself by, and writes none. The row rule on the table, which names this role already, shows it
-- the pools of one organisation alone. A run that is not told the name is refused, and keeps
-- nothing.
DO $$
DECLARE
    platform text := nullif(current_setting('firstorder.platform', true), '');
BEGIN
    IF platform IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations grant the platform''s database role the read of how many slots a pool has, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT SELECT (slots) ON pools TO %I', platform);
END
$$;
