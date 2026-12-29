-- SPDX-License-Identifier: Apache-2.0
-- How far the engine has taken what arrived for each organisation, beside how far it has
-- followed its log.

-- The number of the last arrival that the engine took from the organisation's inbox, or 0
-- while it has taken none. The release before this one makes a place without naming the
-- column, so the column has a default, and an organisation that has a place already has
-- taken nothing: no program took an arrival before this one.
ALTER TABLE places ADD COLUMN taken bigint NOT NULL DEFAULT 0;

-- The platform's database role writes the column by what it holds on the whole table. The
-- callers' reads it, of its own organisation alone, by the row rule that names it already,
-- and reads nothing else of a place. A run that is not told the name is refused, and keeps
-- nothing.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
BEGIN
    IF callers IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations grant the callers'' database role the read of what the engine has taken, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT SELECT (org, taken) ON places TO %I', callers);
END
$$;
