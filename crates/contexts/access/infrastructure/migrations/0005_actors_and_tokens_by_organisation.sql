-- SPDX-License-Identifier: Apache-2.0
-- The actors and the tokens, each kept by its organisation: the organisation first in
-- every key, a platform's actor for each organisation, and a row rule on both tables.

-- Each actor and each token is its organisation's. Every program before this one serves
-- one organisation, `local`, so each row that one of them kept is `local`'s. The release
-- before this one names no organisation where it keeps a row; a later release drops the
-- default.
ALTER TABLE actors ADD COLUMN org org_id NOT NULL DEFAULT 'local';
ALTER TABLE tokens ADD COLUMN org org_id NOT NULL DEFAULT 'local';

-- The organisation comes first in every key, so that no key reaches into another
-- organisation's rows and none tells one organisation of another's values: an actor's id
-- and a person's address are unique in their organisation, a token's hash in its own, and
-- a token and a member name an actor of their own organisation. Each organisation keeps
-- one platform's actor. The release before this one keeps an actor by the keys that this
-- replaces, so it no longer keeps one on a database that this one migrated.
ALTER TABLE tokens DROP CONSTRAINT tokens_actor_fkey;
ALTER TABLE members DROP CONSTRAINT members_actor_fkey;
ALTER TABLE actors
    DROP CONSTRAINT actors_pkey,
    DROP CONSTRAINT actors_email_key,
    ADD CONSTRAINT actors_pkey PRIMARY KEY (org, id),
    ADD CONSTRAINT actors_email_key UNIQUE (org, email);
DROP INDEX actors_one_platform;
CREATE UNIQUE INDEX actors_one_platform ON actors (org) WHERE kind = 'platform';
ALTER TABLE tokens
    DROP CONSTRAINT tokens_pkey,
    ADD CONSTRAINT tokens_pkey PRIMARY KEY (org, hash),
    ADD CONSTRAINT tokens_actor_fkey FOREIGN KEY (org, actor) REFERENCES actors (org, id);
ALTER TABLE members
    ADD CONSTRAINT members_actor_fkey FOREIGN KEY (org, actor) REFERENCES actors (org, id);
DROP INDEX tokens_actor;
CREATE INDEX tokens_actor ON tokens (org, actor, ends);

-- An actor's row and a token's are read and written, by either of access's database
-- roles, in their organisation's transactions alone, as a member's are. A run that is not
-- told both names is refused, and keeps nothing, as the migration that grants is.
ALTER TABLE actors ENABLE ROW LEVEL SECURITY;
ALTER TABLE tokens ENABLE ROW LEVEL SECURITY;

DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
    rule text := 'CREATE POLICY one_organisation ON %I TO %I, %I
        USING (org = nullif(current_setting(%L, true), %L))
        WITH CHECK (org = nullif(current_setting(%L, true), %L))';
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'Access''s migrations put a row rule on the actors and the tokens for the callers'' database role and for the platform''s, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which access''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format(rule, 'actors', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format(rule, 'tokens', callers, platform, 'firstorder.key', '', 'firstorder.key', '');
END
$$;
