-- SPDX-License-Identifier: Apache-2.0
-- How an installation of an app of the program's comes to belong to an organisation: the
-- consent that a member brings back from the app's service, and the installation, once it
-- is bound.

-- One row for each consent, from when its member comes back with it. The code is what the
-- service gave the member's browser, and is exchanged there once, to ask who the person is;
-- it is kept whole, since the service asks for the code itself, and only until the consent
-- has an outcome: a row holds a code, or an outcome and when, and never both or neither. The
-- installation that it names is what the return said, and nothing here says that it is the
-- person's. An outcome names no other organisation. A row that has one stays, for whoever
-- asks what came of the consent. The release before this one keeps no consent, and reads
-- none.
CREATE TABLE consents (
    org org_id NOT NULL,
    id uuid NOT NULL,
    member uuid NOT NULL,
    app text NOT NULL,
    installation text NOT NULL,
    code text CHECK (code <> ''),
    kept timestamptz NOT NULL,
    outcome text CHECK (outcome IN (
        'bound', 'elsewhere', 'no_right', 'not_theirs', 'members_unread', 'unverified', 'lost'
    )),
    ended timestamptz,
    PRIMARY KEY (org, id),
    FOREIGN KEY (org, member) REFERENCES members (org, actor),
    CONSTRAINT consents_a_code_until_an_outcome CHECK (
        (code IS NULL) = (outcome IS NOT NULL) AND (ended IS NULL) = (outcome IS NULL)
    )
);

-- One row for each installation that is bound to an organisation, kept in the transaction
-- that keeps its route: the service's name for the account that it is on, which a page shows
-- and nothing is found by; whether it reaches every repository of the account or those that
-- were chosen; who bound it, and when. That no other organisation has it is the key of
-- `routes` to hold, which is of no organisation: this table's keys begin with the
-- organisation, as each table's that carries one do, and so hold it in one organisation
-- alone. No release before this one kept a route, so none stands without its row here.
CREATE TABLE installations (
    org org_id NOT NULL,
    app text NOT NULL,
    installation text NOT NULL,
    account text NOT NULL CHECK (account <> ''),
    selection text NOT NULL CHECK (selection IN ('all', 'chosen')),
    member uuid NOT NULL,
    bound timestamptz NOT NULL,
    PRIMARY KEY (org, app, installation),
    FOREIGN KEY (org, member) REFERENCES members (org, actor)
);

-- A row of either is read and written in its organisation's transactions alone. The callers'
-- database role, as which the front runs, keeps a consent and its code, column by column, so
-- that it writes no outcome; and it is granted no read of the table, so that what the
-- internet reaches never reads a code again. The platform's, as which the engine runs, reads
-- a consent with its code, writes its outcome and when and takes its code away, and changes
-- nothing else of it. It alone keeps an installation, and its route: for that it reads the
-- routes, whose row says whether the installation is another organisation's, and adds one.
-- Neither changes a route, or takes one away. Each rule is for both, so that a later
-- migration that lets either read more opens no other organisation's rows to it. A run that
-- is not told both names is refused, and keeps nothing, as the migrations that grant before
-- this one are.
ALTER TABLE consents ENABLE ROW LEVEL SECURITY;
ALTER TABLE installations ENABLE ROW LEVEL SECURITY;

DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
    rule text := 'CREATE POLICY one_organisation ON %I TO %I, %I
        USING (org = nullif(current_setting(%L, true), %L))
        WITH CHECK (org = nullif(current_setting(%L, true), %L))';
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'Access''s migrations put a row rule on the consents and on the installations for the callers'' database role and for the platform''s, and grant to each what its part of a binding needs, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which access''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format(rule, 'consents', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format(rule, 'installations', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format('GRANT INSERT (org, id, member, app, installation, code, kept) ON consents TO %I', callers);
    EXECUTE format('GRANT SELECT, UPDATE (code, outcome, ended) ON consents TO %I', platform);
    EXECUTE format('GRANT INSERT ON installations TO %I', platform);
    EXECUTE format('GRANT SELECT, INSERT ON routes TO %I', platform);
END
$$;
