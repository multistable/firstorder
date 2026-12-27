-- SPDX-License-Identifier: Apache-2.0
-- What arrives from outside for an organisation: its inbox, one row for each arrival, and
-- the newest number that the inbox gave, with the row rule on both tables and what the
-- board's two database roles may do with them.

-- An arrival is told once: a second of the same key in its organisation is not kept,
-- whether or not the first was taken. It has a body until a unit takes it, and from then
-- the time of that unit and no body, so that what was told is not kept longer than it is
-- needed, and its key still stands. A kind is any text, since a newer program may keep one
-- that this release does not know. A trace is the one line `traceparent`.
CREATE TABLE inbox (
    org text COLLATE "C" NOT NULL,
    number bigint NOT NULL CHECK (number > 0),
    kind text NOT NULL,
    key text NOT NULL CHECK (char_length(key) BETWEEN 1 AND 255),
    body text,
    trace text CHECK (char_length(trace) = 55),
    taken_at timestamptz,
    PRIMARY KEY (org, number),
    UNIQUE (org, key),
    CONSTRAINT inbox_body_until_taken CHECK ((body IS NULL) = (taken_at IS NOT NULL))
);

-- The newest number of each organisation's inbox: a unit that keeps an arrival holds the
-- organisation's row until it ends, so that whoever reads an arrival can read every one
-- before it. An organisation for which nothing arrived has no row; the unit that keeps its
-- first makes the row at 0, and moves it on before it ends.
CREATE TABLE arrivals (
    org text COLLATE "C" PRIMARY KEY,
    number bigint NOT NULL CHECK (number >= 0)
);

ALTER TABLE inbox ENABLE ROW LEVEL SECURITY;
ALTER TABLE arrivals ENABLE ROW LEVEL SECURITY;

-- The callers' database role keeps arrivals, never one as already taken, and reads of the
-- inbox only which keys it holds, which is what tells a repeat, and never a body. It reads
-- its organisation's newest number, makes it and moves it on. The platform's reads the
-- arrivals and takes them, for which it may change an arrival's body and its time and no
-- other column; it keeps none and moves no number. Bound to an organisation it reads that
-- one's newest number, and bound to none each organisation's, a number alone, and no row of
-- the inbox. Neither deletes a row.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
    ruled text;
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'The board''s migrations grant the inbox to the callers'' database role and to the platform''s, and were not told both names, as the settings `firstorder.callers` and `firstorder.platform`.';
    END IF;
    FOREACH ruled IN ARRAY ARRAY['arrivals', 'inbox'] LOOP
        EXECUTE format(
            'CREATE POLICY one_organisation ON %I TO %I, %I
                USING (org = nullif(current_setting(%L, true), %L))
                WITH CHECK (org = nullif(current_setting(%L, true), %L))',
            ruled, callers, platform, 'firstorder.key', '', 'firstorder.key', ''
        );
    END LOOP;
    EXECUTE format(
        'CREATE POLICY the_platform_looks ON arrivals FOR SELECT TO %I
            USING (nullif(current_setting(%L, true), %L) IS NULL)',
        platform, 'firstorder.key', ''
    );
    EXECUTE format('GRANT INSERT (org, number, kind, key, body, trace), SELECT (org, key) ON inbox TO %I', callers);
    EXECUTE format('GRANT SELECT, INSERT, UPDATE ON arrivals TO %I', callers);
    EXECUTE format('GRANT SELECT, UPDATE (body, taken_at) ON inbox TO %I', platform);
    EXECUTE format('GRANT SELECT ON arrivals TO %I', platform);
END
$$;
