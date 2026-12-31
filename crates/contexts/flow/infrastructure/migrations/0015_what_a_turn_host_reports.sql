-- SPDX-License-Identifier: Apache-2.0
-- What the turn host of an attempt reports of it, on the attempt's row; and the right of
-- the callers' database role to keep it.

-- `started_at` is when it reported first, and `spend` what the attempt had spent at its
-- last report, in millionths of a US dollar: both are there from its first report on, of
-- an attempt that a pool claimed. `doing` is what its agent last noted that it does, as a
-- text of 1 to 200 characters, and `doing_at` when a report last said it. The row goes
-- with its attempt, so a turn's next attempt starts with none of them.
ALTER TABLE attempts
    ADD COLUMN doing text,
    ADD COLUMN doing_at timestamptz,
    ADD COLUMN spend bigint,
    ADD COLUMN started_at timestamptz,
    ADD CONSTRAINT attempts_reported_whole CHECK ((spend IS NULL) = (started_at IS NULL)),
    ADD CONSTRAINT attempts_reported_once_claimed CHECK (started_at IS NULL OR runner IS NOT NULL),
    ADD CONSTRAINT attempts_doing_whole CHECK ((doing IS NULL) = (doing_at IS NULL)),
    ADD CONSTRAINT attempts_doing_once_reported CHECK (doing IS NULL OR started_at IS NOT NULL);

-- A turn host's report is answered as the callers' database role, which changes these four
-- and when the claim was last heard of, as it may already. A run that is not told the name
-- is refused, and keeps nothing.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
BEGIN
    IF callers IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations grant the callers'' database role what a turn host''s report keeps, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT UPDATE (doing, doing_at, spend, started_at) ON attempts TO %I', callers);
END
$$;
