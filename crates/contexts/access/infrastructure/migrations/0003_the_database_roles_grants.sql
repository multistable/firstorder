-- SPDX-License-Identifier: Apache-2.0
-- What access's two database roles, the callers' and the platform's, may do with its
-- tables: the run of migrations is told their names, and no migration makes a role.

-- The callers' database role keeps a person's actor and token, as the first token does,
-- reads a request's token, and reads the actors that a policy names. The platform's keeps
-- the platform's actor, and reads the actors that a policy names; it reaches no token.
-- Neither updates or deletes a row, and neither reads the history of migrations, which the
-- migrations' role alone writes. A run that is told no names, as one by hand is, grants
-- to the role that runs it, which owns the tables already: the database roles then hold
-- nothing, and are refused at their first read.
DO $$
BEGIN
    EXECUTE format(
        'GRANT SELECT, INSERT ON actors, tokens TO %I',
        coalesce(nullif(current_setting('firstorder.callers', true), ''), current_user)
    );
    EXECUTE format(
        'GRANT SELECT, INSERT ON actors TO %I',
        coalesce(nullif(current_setting('firstorder.platform', true), ''), current_user)
    );
END
$$;
