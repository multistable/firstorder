-- SPDX-License-Identifier: Apache-2.0
-- A request to sign in that has ended is taken away, as its organisation keeps the next.

-- Anybody may ask to sign in, and each asking keeps a row, which is of no use once the
-- request has ended. The index finds an organisation's ended ones by when they were asked,
-- so that whoever asks reads none of those that still stand.
CREATE INDEX sign_in_requests_asked ON sign_in_requests (org, asked);

-- The callers' database role keeps the requests, and so it is the one that takes the ended
-- ones away. The row rule binds that as it binds the rest: a transaction reaches the
-- requests of its own organisation alone. The platform's is granted nothing of them, as
-- before. A run that is not told both names is refused, and keeps nothing, as the migration
-- that made the table is.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'Access''s migrations let the callers'' database role take the ended requests to sign in away, and were not told both database roles'' names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which access''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT DELETE ON sign_in_requests TO %I', callers);
END
$$;
