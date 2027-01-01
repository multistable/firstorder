-- SPDX-License-Identifier: Apache-2.0
-- An organisation's pause as the lines of the log tell it: the pause's own line on the
-- organisation's row, its reason only where one was given, and the cards that it kept back,
-- which are due once the organisation is resumed; and the right of the callers' database role
-- to mark an attempt as stopped, so that a turn host's report is answered to stop, and stays
-- so, whether an engine runs or not.

-- `paused_line` is the number of the pause's line of the log, which each stop that the pause
-- causes names as its cause. Since when, by whom and by which line are there together, and
-- why only while the organisation is paused, where whoever paused it said it. No release kept
-- a pause before this one, so no row is left without the line.
ALTER TABLE organisation_flow
    ADD COLUMN paused_line bigint,
    DROP CONSTRAINT organisation_flow_check,
    ADD CONSTRAINT organisation_flow_paused_whole
        CHECK (num_nulls(paused_since, paused_by, paused_line) IN (0, 3)),
    ADD CONSTRAINT organisation_flow_why_while_paused
        CHECK (paused_why IS NULL OR paused_since IS NOT NULL);

-- When a pause last kept back the offer of the card's turn, null where the card waits for no
-- resuming. A time, since the platform's database role reads the table across organisations,
-- and a table so read holds ids, numbers and times alone.
ALTER TABLE runs ADD COLUMN held_back_at timestamptz;

-- The cards that wait for their organisation to be resumed, which the engine makes due as it
-- follows the line of the resuming.
CREATE INDEX runs_held_back ON runs (org, card) WHERE held_back_at IS NOT NULL;

-- The callers' database role keeps the pause's line beside the rest of the pause, and marks as
-- stopped an attempt whose report a pause answers to stop. The platform's reads the line, which
-- is a number, and still neither who paused the organisation nor why. A run that is not told
-- both names is refused, and keeps nothing.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations grant the callers'' database role the line of a pause and the stop of an attempt, and the platform''s the line of a pause, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT UPDATE (paused_line) ON organisation_flow TO %I', callers);
    EXECUTE format('GRANT UPDATE (stopped_at) ON attempts TO %I', callers);
    EXECUTE format('GRANT SELECT (paused_line) ON organisation_flow TO %I', platform);
END
$$;
