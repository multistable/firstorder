-- SPDX-License-Identifier: Apache-2.0
-- What the server's two roles may do with access's tables: the run of migrations is told
-- their names, and no migration makes a role.

-- The front's role and the engine's each read and keep actors and tokens: the front a
-- person's, as a token is kept and read, and the engine the platform's. Neither updates
-- or deletes a row, and neither reads the history of migrations, which the migrations'
-- role alone writes. A run that is told no names, as one by hand is, grants to the role
-- that runs it, which owns the tables already: the server's roles then hold nothing, and
-- are refused at their first read.
DO $$
BEGIN
    EXECUTE format(
        'GRANT SELECT, INSERT ON actors, tokens TO %I, %I',
        coalesce(nullif(current_setting('firstorder.front', true), ''), current_user),
        coalesce(nullif(current_setting('firstorder.engine', true), ''), current_user)
    );
END
$$;
