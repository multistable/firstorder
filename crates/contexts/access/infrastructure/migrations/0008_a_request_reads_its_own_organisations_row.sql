-- SPDX-License-Identifier: Apache-2.0
-- The callers' database role reads the row of its own organisation, so that a request's
-- token is read beside whether its organisation was removed. The list of organisations
-- carried no row rule until now, and neither database role was granted it.

-- An organisation's row is read, by either of access's database roles, in its own
-- transactions alone: those whose key is its `id`. A transaction bound to none reads none.
-- The rule is enabled and not forced, as on the other tables, so that the tables' owner,
-- the migrations' role, still makes an organisation and lists them all. It names both
-- roles, so that a later migration that lets the platform's read the table opens no other
-- organisation's row to it; the platform's is granted nothing here, since nothing that
-- runs as it reads one. A run that is not told both names is refused, and keeps nothing,
-- as the migrations that grant before this one are.
ALTER TABLE organisations ENABLE ROW LEVEL SECURITY;

DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'Access''s migrations put a row rule on the organisations for the callers'' database role and for the platform''s, and let the callers'' read them, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which access''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format(
        'CREATE POLICY one_organisation ON organisations TO %I, %I
            USING (id = nullif(current_setting(%L, true), %L))
            WITH CHECK (id = nullif(current_setting(%L, true), %L))',
        callers, platform, 'firstorder.key', '', 'firstorder.key', ''
    );
    EXECUTE format('GRANT SELECT ON organisations TO %I', callers);
END
$$;
