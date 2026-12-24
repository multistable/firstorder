-- SPDX-License-Identifier: Apache-2.0
-- What access's two database roles, the callers' and the platform's, may do with its
-- tables: the run of migrations is told their names, and no migration makes a role.

-- The callers' database role keeps a person's actor and token, as the first token does,
-- reads a request's token, and reads the actors that a policy names. The platform's keeps
-- the platform's actor, and reads the actors that a policy names; it reaches no token.
-- Neither updates or deletes a row, and neither reads the history of migrations, which the
-- migrations' role alone writes. A run that is not told both names, as one by hand is
-- unless it sets them, is refused, and keeps nothing: a run that granted nothing would be
-- kept, and no later run would grant again.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'Access''s migrations grant to the callers'' database role and to the platform''s, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which access''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT SELECT, INSERT ON actors, tokens TO %I', callers);
    EXECUTE format('GRANT SELECT, INSERT ON actors TO %I', platform);
END
$$;
