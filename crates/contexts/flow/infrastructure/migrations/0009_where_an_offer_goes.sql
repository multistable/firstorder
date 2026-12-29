-- SPDX-License-Identifier: Apache-2.0
-- What says where the offer of a turn's attempt goes: the order in which pools were made, and
-- what the platform's database role reads of it.

-- The place of a pool among all that were made: an organisation's default pool is its first.
-- A pool that is made later has a greater number, and numbers may be skipped.
ALTER TABLE pools ADD COLUMN made bigint GENERATED ALWAYS AS IDENTITY;

-- The role reads of a pool its id and that number, and of an organisation since when it is
-- paused, by the row rules that name it already, and nothing else of either: not what a pool
-- proves itself by, nor who paused the organisation, nor why. A run that is not told the name
-- is refused, and keeps nothing.
DO $$
DECLARE
    platform text := nullif(current_setting('firstorder.platform', true), '');
BEGIN
    IF platform IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations grant the platform''s database role the read of where an offer goes, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT SELECT (org, id, made) ON pools TO %I', platform);
    EXECUTE format('GRANT SELECT (org, paused_since) ON organisation_flow TO %I', platform);
END
$$;
