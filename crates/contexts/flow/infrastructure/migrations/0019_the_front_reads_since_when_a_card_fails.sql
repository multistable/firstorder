-- SPDX-License-Identifier: Apache-2.0
-- Since when the program fails at a card, to be read by the server's part that answers
-- requests, which says there why the card waits. The engine alone writes it, and no line of
-- the card's log says it.

-- The callers' database role reads three columns of a card's due time: the organisation, the
-- card, and since when its step has failed. It reads no other, not when the card is due, and
-- writes none. The row rule on the table, which names this role already, shows it the rows of
-- one organisation alone. A run that is not told the name is refused, and keeps nothing.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
BEGIN
    IF callers IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations grant the callers'' database role the read of since when the program fails at a card, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT SELECT (org, card, failing_since) ON runs TO %I', callers);
END
$$;
