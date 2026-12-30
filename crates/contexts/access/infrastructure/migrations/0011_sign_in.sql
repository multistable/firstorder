-- SPDX-License-Identifier: Apache-2.0
-- How each member signs in: the invitation by which they first do, or the identity that
-- they are bound to from then on.

-- One row for each member who was invited or is bound, and none for a member who was
-- neither. An invitation is its code's digest and when it ends, and never the code itself.
-- A binding is the issuer and the subject of an identity. A row is one of the two, whole,
-- so that no code still opens the place of a member who is bound; `since` is when it came
-- to say what it says. An identity is bound to one member of an organisation at most, and
-- the row of whoever signs in is found by that key. The rows of the members who are only
-- invited hold nulls there, which never meet.
CREATE TABLE member_bindings (
    org org_id NOT NULL REFERENCES organisations (id),
    member uuid NOT NULL,
    issuer text,
    subject text,
    code bytea CHECK (length(code) = 32),
    ends timestamptz,
    since timestamptz NOT NULL,
    PRIMARY KEY (org, member),
    UNIQUE (org, issuer, subject),
    FOREIGN KEY (org, member) REFERENCES members (org, actor),
    CONSTRAINT member_bindings_invited_or_bound CHECK (
        (issuer IS NOT NULL AND subject IS NOT NULL AND code IS NULL AND ends IS NULL)
        OR (issuer IS NULL AND subject IS NULL AND code IS NOT NULL AND ends IS NOT NULL)
    )
);

-- A row is read and written in its organisation's transactions alone, as an actor's is.
-- The callers' database role reads the members, as each signs in, is invited or is
-- unbound, and still adds and changes none of them. Of these rows it reads and adds each,
-- and changes what one says, but never whose it is; it takes none away. The platform's
-- reaches neither the members nor these rows, since nothing that runs as it reads them.
-- The row rule is for both, so that a later migration that lets the platform's read them
-- opens no other organisation's rows to it. A run that is not told both names is refused,
-- and keeps nothing, as the migration that grants is.
ALTER TABLE member_bindings ENABLE ROW LEVEL SECURITY;

DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
    rule text := 'CREATE POLICY one_organisation ON %I TO %I, %I
        USING (org = nullif(current_setting(%L, true), %L))
        WITH CHECK (org = nullif(current_setting(%L, true), %L))';
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'Access''s migrations put a row rule on the members'' invitations and bindings for the callers'' database role and for the platform''s, and grant them to the callers'', and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which access''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format(rule, 'member_bindings', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format('GRANT SELECT ON members TO %I', callers);
    EXECUTE format('GRANT SELECT, INSERT ON member_bindings TO %I', callers);
    EXECUTE format('GRANT UPDATE (issuer, subject, code, ends, since) ON member_bindings TO %I', callers);
END
$$;
