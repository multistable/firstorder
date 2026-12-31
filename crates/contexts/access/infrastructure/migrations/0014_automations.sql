-- SPDX-License-Identifier: Apache-2.0
-- Each automation of an organisation, by the id that whoever made it chose.

-- An automation's actor has no address, so this row is what says which automation the
-- actor is. The id is checked as the type that reads it checks one, so that no row holds
-- an id that does not read. One organisation gives an id once, and an actor is one
-- automation. An automation's actor that was kept before this one has no row, and is found
-- by its token as it was: the release before this one keeps no automation by an id, and
-- reads none.
CREATE TABLE automations (
    org org_id NOT NULL REFERENCES organisations (id),
    id text COLLATE "C" NOT NULL CHECK (id ~ '^[a-z]([a-z0-9-]{0,61}[a-z0-9])?$'),
    actor uuid NOT NULL,
    PRIMARY KEY (org, id),
    UNIQUE (org, actor),
    FOREIGN KEY (org, actor) REFERENCES actors (org, id)
);

-- Neither database role is granted anything of it, since nothing that is served makes an
-- automation or asks for one by its id: the migrations' database role, which owns the
-- table, makes one. The row rule is for both roles, so that a later migration that lets
-- one of them read opens no other organisation's rows to it. A run that is not told both
-- names is refused, and keeps nothing, as the migrations that grant are.
ALTER TABLE automations ENABLE ROW LEVEL SECURITY;

DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
    rule text := 'CREATE POLICY one_organisation ON %I TO %I, %I
        USING (org = nullif(current_setting(%L, true), %L))
        WITH CHECK (org = nullif(current_setting(%L, true), %L))';
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'Access''s migrations put a row rule on the automations for the callers'' database role and for the platform''s, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which access''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format(rule, 'automations', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
END
$$;
