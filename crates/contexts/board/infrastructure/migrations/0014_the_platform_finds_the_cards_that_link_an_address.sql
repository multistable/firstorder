-- SPDX-License-Identifier: Apache-2.0
-- What the platform's database role reads of the cards' links: which cards link an
-- address, so that the program finds the cards that something from outside is about.

-- The role reads of a link its card and its target, by the row rule that names the role
-- already, so in its organisation's transactions alone; and nothing else of it, not its
-- id, which the look-up does not ask for. It keeps, changes and removes none. A run that
-- is not told the name is refused, and keeps nothing.
DO $$
DECLARE
    platform text := nullif(current_setting('firstorder.platform', true), '');
BEGIN
    IF platform IS NULL THEN
        RAISE EXCEPTION 'The board''s migrations grant the platform''s database role the read of which cards link an address, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the board''s `migrate` sets from the database roles that it is given.';
    END IF;
    EXECUTE format('GRANT SELECT (org, card, form, locator) ON links TO %I', platform);
END
$$;
