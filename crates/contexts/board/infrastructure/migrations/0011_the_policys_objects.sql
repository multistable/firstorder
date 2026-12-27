-- SPDX-License-Identifier: Apache-2.0
-- What is kept of each object of the policy beside the policy, with the row rule on it and
-- what the board's callers' database role may do with it.

-- An object is named by its collection and its id in its organisation. Its spec is in the
-- policy's files, and its etag is worked out at each read, so neither is here. One that has
-- no row came with a policy's files: it is at generation 1 and managed by hand. A manager
-- is the text of its JSON, its kind and its own id, and null where the object is managed by
-- hand; its kind is any text, since a newer program may write one that this release does
-- not know. A generation is a number that JSON keeps exactly.
CREATE TABLE objects (
    org text COLLATE "C" NOT NULL,
    collection text COLLATE "C" NOT NULL CHECK (collection <> ''),
    id text COLLATE "C" NOT NULL CHECK (char_length(id) BETWEEN 1 AND 63),
    generation bigint NOT NULL CHECK (generation BETWEEN 1 AND 9007199254740991),
    manager text,
    PRIMARY KEY (org, collection, id)
);

ALTER TABLE objects ENABLE ROW LEVEL SECURITY;

-- The callers' database role reads its organisation's rows, makes them and moves them on,
-- and deletes none. The platform's is granted nothing here, since no call of its reads an
-- object, and stands under the same row rule as in every table of the board's.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'The board''s migrations grant what is kept of the policy''s objects to the callers'' database role, and name the platform''s in its row rule, and were not told both names, as the settings `firstorder.callers` and `firstorder.platform`.';
    END IF;
    EXECUTE format(
        'CREATE POLICY one_organisation ON objects TO %I, %I
            USING (org = nullif(current_setting(%L, true), %L))
            WITH CHECK (org = nullif(current_setting(%L, true), %L))',
        callers, platform, 'firstorder.key', '', 'firstorder.key', ''
    );
    EXECUTE format('GRANT SELECT, INSERT, UPDATE ON objects TO %I', callers);
END
$$;
