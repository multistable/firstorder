-- SPDX-License-Identifier: Apache-2.0
-- A token has an id, by which it is ended before its time.

-- The id names a token to whoever does not hold it. The table draws it: for each token that
-- it holds already, and for each that it is given, since neither this release nor the one
-- before it names one.
ALTER TABLE tokens
    ADD COLUMN id uuid NOT NULL DEFAULT gen_random_uuid(),
    ADD CONSTRAINT tokens_id_key UNIQUE (org, id);

-- A token that is ended before its time ends at the time of the transaction that ends it:
-- as it was made, where that transaction made it too, and earlier, where the clock was set
-- back in between. So the check that each token ends after it was made goes.
ALTER TABLE tokens DROP CONSTRAINT tokens_check;

-- The callers' database role, as which the front runs, moves a token's end, and changes
-- nothing else of it; the platform's changes none, and neither deletes one. A run that is
-- not told the role's name is refused, and keeps nothing, as the migrations that grant
-- before this one are.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
BEGIN
    IF callers IS NULL THEN
        RAISE EXCEPTION 'Access''s migrations let the callers'' database role end a token, and were not told its name: tell the run it, as the setting `firstorder.callers`, which access''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT UPDATE (ends) ON tokens TO %I', callers);
END
$$;
