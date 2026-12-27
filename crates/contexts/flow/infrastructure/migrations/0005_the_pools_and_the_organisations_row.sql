-- SPDX-License-Identifier: Apache-2.0
-- An organisation's pools, the runners that registered with each, and the flow's own row
-- of the organisation, which keeps its pause; the row rule on the three, and what the
-- callers' database role may do with them.

-- Each pool, by its id in its organisation: its slots, a number by kind of session, so
-- that a new kind needs no migration; and how it proves itself, the issuer and the one
-- subject that it signs the pool's tokens for, both null where the pool shows a token
-- that the program gave it. `active` is the runner that registered last, null until one
-- has: a call takes this row's lock first, so that two calls of one pool take turns.
CREATE TABLE pools (
    org text NOT NULL,
    id text NOT NULL,
    slots json NOT NULL,
    issuer text,
    subject text,
    active text,
    PRIMARY KEY (org, id),
    CHECK ((issuer IS NULL) = (subject IS NULL))
);

-- Each runner that registered with a pool, by the id that it gives itself: the release
-- and the build that it runs, and when it was last heard.
CREATE TABLE runners (
    org text NOT NULL,
    pool text NOT NULL,
    runner text NOT NULL,
    version text NOT NULL,
    build text NOT NULL,
    heard_at timestamptz NOT NULL,
    PRIMARY KEY (org, pool, runner)
);

-- What the flow keeps of an organisation as a whole, one row for each: its pause, since
-- when, by whom and why, all null while it is not paused. The name says whose row it is,
-- since the table `organisations` is another context's, in the same schema.
CREATE TABLE organisation_flow (
    org text PRIMARY KEY,
    paused_since timestamptz,
    paused_by uuid,
    paused_why text,
    CHECK (num_nulls(paused_since, paused_by, paused_why) IN (0, 3))
);

-- Each row is reached in its organisation's transactions alone, by the rule that the
-- tables of the engine's places and the cards' due times carry. No database role reads
-- the three across organisations.
ALTER TABLE pools ENABLE ROW LEVEL SECURITY;
ALTER TABLE runners ENABLE ROW LEVEL SECURITY;
ALTER TABLE organisation_flow ENABLE ROW LEVEL SECURITY;

-- The callers' database role makes a pool, registers its runner, and pauses the
-- organisation and lifts the pause; it changes no more of a pool than its active runner,
-- and deletes no row. The platform's is granted nothing here: no call of the engine's
-- reads a pool yet. A run that is not told both names is refused, and keeps nothing.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
    rule text := 'CREATE POLICY one_organisation ON %I TO %I, %I
        USING (org = nullif(current_setting(%L, true), %L))
        WITH CHECK (org = nullif(current_setting(%L, true), %L))';
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations put a row rule on the tables of the pools for the callers'' database role and for the platform''s, and grant to the callers'', and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format(rule, 'pools', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format(rule, 'runners', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format(rule, 'organisation_flow', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format('GRANT SELECT, INSERT, UPDATE (active) ON pools TO %I', callers);
    EXECUTE format('GRANT SELECT, INSERT, UPDATE (version, build, heard_at) ON runners TO %I', callers);
    EXECUTE format('GRANT SELECT, INSERT, UPDATE (paused_since, paused_by, paused_why) ON organisation_flow TO %I', callers);
END
$$;
