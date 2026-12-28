-- SPDX-License-Identifier: Apache-2.0
-- The platform's database role reads the grants and their revocations: whoever acts on a
-- card is judged by who holds `admin` at the organisation, and the platform reads that
-- judging as a request does. It keeps, updates and deletes none. The row rule of both
-- tables names this role already, so it reads one organisation's rows, in a transaction
-- bound to it, and no other's. The callers' role reads both already.
-- A run that is not told the role's name is refused, and keeps nothing, as the migrations
-- that grant before this one are.
DO $$
DECLARE
    platform text := nullif(current_setting('firstorder.platform', true), '');
BEGIN
    IF platform IS NULL THEN
        RAISE EXCEPTION 'Access''s migrations let the platform''s database role read the grants and their revocations, and were not told its name: tell the run it, as the setting `firstorder.platform`, which access''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT SELECT ON grants, revocations TO %I', platform);
END
$$;
