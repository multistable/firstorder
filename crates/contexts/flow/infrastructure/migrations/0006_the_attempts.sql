-- SPDX-License-Identifier: Apache-2.0
-- Each attempt that is offered, held by a pool, or asked to go and not yet known to be
-- gone; the row rule on it, and what the platform's database role may do with it.

-- One row for each, by its card and its turn: a turn's next attempt has no row while the
-- one before it has. Its kind, its pool and its work order are the offer's, and never
-- change: the order's text is kept as it was written, which `jsonb` would not do.
-- `offered_at` is when it was offered. The runner that claimed it, when the claim was
-- last heard of, whether a call of its pool listed it, and since when it was asked to go,
-- by a stop or since its claim lapsed, are a claimed attempt's alone. A withdrawn offer's
-- row is deleted. No key ties `pool` to the table `pools`: its check would lock the pool's
-- row after a card's attempts, out of the order in which a transaction takes its locks.
CREATE TABLE attempts (
    org text NOT NULL,
    card uuid NOT NULL,
    turn bigint NOT NULL,
    attempt bigint NOT NULL,
    kind text NOT NULL,
    pool text NOT NULL,
    work_order json NOT NULL,
    offered_at timestamptz NOT NULL,
    runner text,
    heard_at timestamptz,
    listed boolean NOT NULL DEFAULT false,
    stopped_at timestamptz,
    lapsed_at timestamptz,
    PRIMARY KEY (org, card, turn),
    CHECK ((runner IS NULL) = (heard_at IS NULL)),
    CHECK (runner IS NOT NULL OR (NOT listed AND num_nonnulls(stopped_at, lapsed_at) = 0))
);

-- Each row is reached in its organisation's transactions alone, by the rule that the
-- flow's other tables of an organisation carry. No database role reads it across
-- organisations.
ALTER TABLE attempts ENABLE ROW LEVEL SECURITY;

-- The platform's database role offers an attempt, takes back an offer and stops a claimed
-- attempt; it changes no more of a row than since when it was stopped. The callers' is
-- granted nothing here: no call of a pool's reads an attempt yet. A run that is not told
-- both names is refused, and keeps nothing.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
    rule text := 'CREATE POLICY one_organisation ON %I TO %I, %I
        USING (org = nullif(current_setting(%L, true), %L))
        WITH CHECK (org = nullif(current_setting(%L, true), %L))';
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations put a row rule on the table of the attempts for the callers'' database role and for the platform''s, and grant to the platform''s, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format(rule, 'attempts', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format('GRANT SELECT, INSERT, UPDATE (stopped_at), DELETE ON attempts TO %I', platform);
END
$$;
