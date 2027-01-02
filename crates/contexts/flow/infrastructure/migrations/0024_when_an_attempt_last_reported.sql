-- SPDX-License-Identifier: Apache-2.0
-- When an attempt's turn host last reported, as far as its reports count as heard, which the
-- server's part that answers requests tells whoever asks why the card waits; and the right of
-- the callers' database role to keep it.

-- A report moves `reported_at`, and with it `doing` and `doing_at`, until the attempt's claim
-- lapsed, and, of an attempt that was stopped, only where its first report, `started_at`, came
-- no later than the stop. So an attempt that was asked to go before it was heard has none,
-- however often it reports after. `heard_at` is no such time: a call of the attempt's pool
-- moves it too. From here on `doing_at` is since when the reports say `doing` in the same
-- words, and no longer when one last said it. The release before this one moves it at every
-- report that says what the turn does, and keeps no `reported_at`. No row is written here: an
-- attempt that reported before is told as heard from its next report that counts.
ALTER TABLE attempts
    ADD COLUMN reported_at timestamptz,
    ADD CONSTRAINT attempts_heard_once_reported CHECK (reported_at IS NULL OR started_at IS NOT NULL);

-- A turn host's report is answered as the callers' database role, which changes this beside
-- what it may already, and reads it by what it holds on the whole table. A run that is not
-- told the name is refused, and keeps nothing.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
BEGIN
    IF callers IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations grant the callers'' database role the write of when an attempt last reported, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT UPDATE (reported_at) ON attempts TO %I', callers);
END
$$;
