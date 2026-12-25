-- SPDX-License-Identifier: Apache-2.0
-- What the flow's two database roles, the callers' and the platform's, may do with its
-- tables, and the row rule on the two that carry an organisation: the run of migrations
-- is told the roles' names, and no migration makes a role.

-- The engine's place and a card's due time are read and written, by either of the two
-- database roles, in their organisation's transactions alone: those whose key is their
-- organisation. The rule is enabled and not forced, so that the tables' owner, the
-- migrations' role, reaches every row. The fleet's row and the history of migrations are
-- no organisation's, and carry no rule.
ALTER TABLE places ENABLE ROW LEVEL SECURITY;
ALTER TABLE runs ENABLE ROW LEVEL SECURITY;

-- The platform's database role, as which the engine is designed to run, also reads every
-- organisation's places and due times in a transaction bound to none, so that it can read
-- which organisations have work, and writes none there: the policy is for reading alone.
-- In a transaction bound to an organisation it is false, so that the platform reads that
-- organisation's rows alone, as either role does. The two tables hold an organisation,
-- numbers, ids and times alone. `serve` runs the store as the migrations' role today,
-- which no row rule binds, so the store's own filters keep the organisations apart there.
--
-- The platform's database role claims, renews and is fenced for the lease, and keeps and
-- reads the engine's places and the cards' due times; it deletes no row. The callers'
-- database role is granted nothing of the flow's: no call of theirs reads it yet. Neither
-- reads the history of migrations, which the migrations' role alone writes. A run that is
-- not told both names, as one by hand is unless it sets them, is refused, and keeps
-- nothing: a run that granted nothing would be kept, and no later run would grant again.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
    rule text := 'CREATE POLICY one_organisation ON %I TO %I, %I
        USING (org = nullif(current_setting(%L, true), %L))
        WITH CHECK (org = nullif(current_setting(%L, true), %L))';
    across text := 'CREATE POLICY every_organisation ON %I FOR SELECT TO %I
        USING (nullif(current_setting(%L, true), %L) IS NULL)';
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations put a row rule on its tables for the callers'' database role and for the platform''s, and grant to the platform''s, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format(rule, 'places', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format(rule, 'runs', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format(across, 'places', platform, 'firstorder.key', '');
    EXECUTE format(across, 'runs', platform, 'firstorder.key', '');
    EXECUTE format('GRANT SELECT, UPDATE ON fleet TO %I', platform);
    EXECUTE format('GRANT USAGE ON SEQUENCE leases TO %I', platform);
    EXECUTE format('GRANT SELECT, INSERT, UPDATE ON places, runs TO %I', platform);
END
$$;
