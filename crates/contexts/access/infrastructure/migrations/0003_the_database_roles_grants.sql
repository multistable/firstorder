-- SPDX-License-Identifier: Apache-2.0
-- What access's two database roles, the callers' and the platform's, may do with its
-- tables: the run of migrations is told their names, and no migration makes a role.

-- The callers' database role and the platform's each read and keep actors and tokens: the
-- callers' a person's, as a token is kept and read, and the platform's the platform's.
-- Neither updates or deletes a row, and neither reads the history of migrations, which the
-- migrations' role alone writes. A run that is told no names, as one by hand is, grants
-- to the role that runs it, which owns the tables already: the database roles then hold
-- nothing, and are refused at their first read.
DO $$
BEGIN
    EXECUTE format(
        'GRANT SELECT, INSERT ON actors, tokens TO %I, %I',
        coalesce(nullif(current_setting('firstorder.callers', true), ''), current_user),
        coalesce(nullif(current_setting('firstorder.platform', true), ''), current_user)
    );
END
$$;
