-- SPDX-License-Identifier: Apache-2.0
-- Since when the oldest work of the whole cell is due, to be read by the server's part that
-- answers requests, beside when the engine's lease runs out: an engine may renew its lease,
-- and no beat of it fail, while what is due waits for longer and longer.

-- The due time of the card that has been due longest, and the time since when the effect (an
-- act owed outside) that has been due longest could be tried, each over every organisation,
-- and none where nothing is due. Each renewal of the lease writes both, once it is kept; a
-- claim and a give-back leave them. The release before this one renews without naming the
-- columns, so each holds none until a renewal of this one. The platform's database role
-- writes them by what it holds on the whole table. They name no organisation and no card.
ALTER TABLE fleet
    ADD COLUMN oldest_due_card timestamptz,
    ADD COLUMN oldest_due_effect timestamptz;

-- The callers' database role reads these two columns too, and is granted no write of them,
-- and no read across organisations of the tables that they are read from. A run that is not
-- told the name is refused, and keeps nothing.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
BEGIN
    IF callers IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations grant the callers'' database role the read of since when the oldest work of the cell is due, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT SELECT (oldest_due_card, oldest_due_effect) ON fleet TO %I', callers);
END
$$;
