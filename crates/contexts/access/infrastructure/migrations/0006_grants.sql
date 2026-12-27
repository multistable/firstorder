-- SPDX-License-Identifier: Apache-2.0
-- The grants, and their revocations: two tables that rows are only ever added to, so that
-- no statement changes what a grant gave, or takes back that it was revoked.

-- Each grant, by the id that its giver made: the member whom it gives a role, the role by
-- its id, the board where it gives it, or none where it is the whole organisation's, who
-- gave it and when. A board is the board's own table's to keep, so none is referenced.
CREATE TABLE grants (
    org org_id NOT NULL REFERENCES organisations (id),
    id uuid NOT NULL,
    member uuid NOT NULL,
    role text NOT NULL,
    board text,
    given_by uuid NOT NULL,
    since timestamptz NOT NULL,
    PRIMARY KEY (org, id),
    FOREIGN KEY (org, member) REFERENCES members (org, actor),
    FOREIGN KEY (org, given_by) REFERENCES actors (org, id)
);
CREATE INDEX grants_member ON grants (org, member);

-- Each revocation, by the id of the grant that it revokes, so that a grant is revoked
-- once: who revoked it and when.
CREATE TABLE revocations (
    org org_id NOT NULL,
    id uuid NOT NULL,
    revoked_by uuid NOT NULL,
    at timestamptz NOT NULL,
    PRIMARY KEY (org, id),
    FOREIGN KEY (org, id) REFERENCES grants (org, id),
    FOREIGN KEY (org, revoked_by) REFERENCES actors (org, id)
);

-- A grant's row and a revocation's are read and written in their organisation's
-- transactions alone, as an actor's are. The callers' database role reads and adds them,
-- and neither database role updates or deletes one. The platform's reaches neither table,
-- since nothing that runs as it reads them. The row rule is for both, so that a later
-- migration that lets the platform's read them opens no other organisation's rows to it.
-- A run that is not told both names is refused, and keeps nothing, as the migration that
-- grants is.
ALTER TABLE grants ENABLE ROW LEVEL SECURITY;
ALTER TABLE revocations ENABLE ROW LEVEL SECURITY;

DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
    rule text := 'CREATE POLICY one_organisation ON %I TO %I, %I
        USING (org = nullif(current_setting(%L, true), %L))
        WITH CHECK (org = nullif(current_setting(%L, true), %L))';
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'Access''s migrations put a row rule on the grants and their revocations for the callers'' database role and for the platform''s, and grant them to the callers'', and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which access''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format(rule, 'grants', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format(rule, 'revocations', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format('GRANT SELECT, INSERT ON grants, revocations TO %I', callers);
END
$$;
