-- SPDX-License-Identifier: Apache-2.0
-- What is kept of whoever signs in, beside the member that they are: the request that they
-- made, from when they ask until their issuer sends them back; and the sign-in of the
-- browser that they signed in from, from then on.

-- One row for each request to sign in. The state and the browser's secret are kept by their
-- digests alone. The nonce and the verifier are kept whole, since an identity token's is
-- compared with the one, and the exchange of the issuer's code sends the other. `invitation`
-- is the digest of the invitation's code that was shown, where one was. `returns` counts the
-- returns that brought the request's own secret, and the first of them alone is taken: a
-- count and no time, so that the one statement that adds a return answers whether another
-- came before it. A return finds its request by the primary key, and nothing looks one up
-- by anything else.
CREATE TABLE sign_in_requests (
    org org_id NOT NULL REFERENCES organisations (id),
    state bytea NOT NULL CHECK (length(state) = 32),
    secret bytea NOT NULL CHECK (length(secret) = 32),
    nonce text NOT NULL,
    verifier text NOT NULL,
    invitation bytea CHECK (length(invitation) = 32),
    asked timestamptz NOT NULL,
    returns integer NOT NULL DEFAULT 0,
    PRIMARY KEY (org, state)
);

-- One row for each browser that a member is signed in from: the digest of the secret that
-- the browser alone holds, whose it is, when it was made and when it was last used, to the
-- minute. How long one lasts unused, and in all, is the program's to say, and the statement
-- that finds one asks both; a row that is past either stays, and finds nobody. A request of
-- a page finds its row by the primary key. The index finds each of a member's, which end
-- together as the member is unbound.
CREATE TABLE sign_ins (
    org org_id NOT NULL,
    secret bytea NOT NULL CHECK (length(secret) = 32),
    member uuid NOT NULL,
    made timestamptz NOT NULL,
    used timestamptz NOT NULL,
    PRIMARY KEY (org, secret),
    FOREIGN KEY (org, member) REFERENCES members (org, actor),
    CONSTRAINT sign_ins_used_once_made CHECK (used >= made)
);

CREATE INDEX sign_ins_member ON sign_ins (org, member);

-- A row of either is read and written in its organisation's transactions alone, as a
-- member's binding is. The callers' database role reads and adds both. Of a request it
-- changes the count of its returns, and nothing that it was asked with, and takes none
-- away. Of a sign-in it changes when it was last used, and neither whose it is nor when it
-- was made; and it takes one away, as that one is signed out of or its member is unbound.
-- The platform's reaches neither, since nothing that runs as it reads them. The row rules
-- are for both, so that a later migration that lets the platform's read them opens no other
-- organisation's rows to it. A run that is not told both names is refused, and keeps
-- nothing, as the migration that grants is.
ALTER TABLE sign_in_requests ENABLE ROW LEVEL SECURITY;
ALTER TABLE sign_ins ENABLE ROW LEVEL SECURITY;

DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
    rule text := 'CREATE POLICY one_organisation ON %I TO %I, %I
        USING (org = nullif(current_setting(%L, true), %L))
        WITH CHECK (org = nullif(current_setting(%L, true), %L))';
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'Access''s migrations put a row rule on the requests to sign in and on the browsers'' sign-ins for the callers'' database role and for the platform''s, and grant them to the callers'', and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which access''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format(rule, 'sign_in_requests', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format(rule, 'sign_ins', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format('GRANT SELECT, INSERT ON sign_in_requests TO %I', callers);
    EXECUTE format('GRANT UPDATE (returns) ON sign_in_requests TO %I', callers);
    EXECUTE format('GRANT SELECT, INSERT, DELETE ON sign_ins TO %I', callers);
    EXECUTE format('GRANT UPDATE (used) ON sign_ins TO %I', callers);
END
$$;
