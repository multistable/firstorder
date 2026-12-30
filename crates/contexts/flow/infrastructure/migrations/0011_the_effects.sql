-- SPDX-License-Identifier: Apache-2.0
-- Each effect that is owed outside, with its tries and its times; the row rule on it, and
-- what the platform's database role may do with it.

-- One row for each, by its id: a card owes one of a kind at the most. `kind` is a number
-- that the program gives each kind. `tries` counts the tries that began. An effect is due
-- at `due_at`, and never before `try_ends_at`, the end of the try that began last, which
-- is null once that try was settled. `failing_since` is since when its tries fail.
--
-- The platform's database role reads the row across organisations, to find who owes one
-- that is due. So a column of it, beside the organisation's, is an id, a number or a
-- time, for good: what an effect needs beside them is its own kind's to keep, in a table
-- of its own that no database role reads across organisations.
CREATE TABLE effects (
    org text COLLATE "C" NOT NULL,
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    card uuid NOT NULL,
    kind smallint NOT NULL,
    tries integer NOT NULL DEFAULT 0,
    due_at timestamptz NOT NULL,
    try_ends_at timestamptz,
    failing_since timestamptz,
    PRIMARY KEY (org, id),
    UNIQUE (org, card, kind)
);

-- Serves the read of an organisation's effects whose next try may begin by a time, the
-- earliest first. `GREATEST` passes over a null.
CREATE INDEX effects_due ON effects (org, GREATEST(due_at, try_ends_at), id);

-- Each row is reached in its organisation's transactions alone, by the rule that the
-- flow's other tables of an organisation carry, but that the platform's database role
-- reads each in a transaction bound to none, as it reads the due times.
ALTER TABLE effects ENABLE ROW LEVEL SECURITY;

-- The platform's database role owes an effect, keeps what became of its tries, and
-- removes it once it is owed no more; no statement changes its card or its kind. The
-- callers' is granted nothing here. A run that is not told both names is refused, and
-- keeps nothing.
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
        RAISE EXCEPTION 'The flow''s migrations put a row rule on the table of the effects for the callers'' database role and for the platform''s, and grant to the platform''s, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format(rule, 'effects', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format(across, 'effects', platform, 'firstorder.key', '');
    EXECUTE format('GRANT SELECT, INSERT, UPDATE (tries, due_at, try_ends_at, failing_since), DELETE ON effects TO %I', platform);
END
$$;
