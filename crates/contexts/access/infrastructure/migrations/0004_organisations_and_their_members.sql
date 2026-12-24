-- SPDX-License-Identifier: Apache-2.0
-- The organisations, and their members: the first tables that carry an organisation.

-- An organisation's id, as `OrganisationId` reads one: a lower-case letter, then 1 to 38
-- lower-case letters, digits or hyphens, compared byte by byte.
CREATE DOMAIN org_id AS text COLLATE "C" CHECK (VALUE ~ '^[a-z][a-z0-9-]{1,38}$');

-- Each organisation, by its id: when its unit made it, and when it was removed, which
-- nothing writes yet. A removed organisation's row stays, so that its id is never given
-- again. The table is the list of organisations itself, and carries no row rule.
CREATE TABLE organisations (
    id org_id PRIMARY KEY,
    made timestamptz NOT NULL,
    removed timestamptz CHECK (removed >= made)
);

-- Each member of an organisation: the organisation, first in every key, and the member's
-- actor.
CREATE TABLE members (
    org org_id NOT NULL REFERENCES organisations (id),
    actor uuid NOT NULL REFERENCES actors (id),
    PRIMARY KEY (org, actor)
);

-- A member's row is read and written, by either of access's database roles, in its
-- organisation's transactions alone: those whose key is its organisation. A transaction
-- bound to none reaches none. The rule is enabled and not forced, so that the tables'
-- owner, the migrations' role, reaches every row. A run that is not told both names is
-- refused, and keeps nothing, as the migration that grants is.
ALTER TABLE members ENABLE ROW LEVEL SECURITY;

DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'Access''s migrations put a row rule on the members for the callers'' database role and for the platform''s, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which access''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format(
        'CREATE POLICY one_organisation ON members TO %I, %I
            USING (org = nullif(current_setting(%L, true), %L))
            WITH CHECK (org = nullif(current_setting(%L, true), %L))',
        callers, platform, 'firstorder.key', '', 'firstorder.key', ''
    );
END
$$;
