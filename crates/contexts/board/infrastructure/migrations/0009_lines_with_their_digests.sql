-- SPDX-License-Identifier: Apache-2.0
-- Each line of the log is kept with its digest, the digest of the line before it and its
-- salt, from an organisation's first line on, so that a line changed after it was kept is
-- found.

-- A line kept before it carried a digest is given none here: a digest made after the fact
-- would vouch for whatever the row says today. So a database that holds a line is refused,
-- and the board's tables are left as they were. The program asks as much before it runs any
-- context's migrations; a line kept since is refused here, by a code that the program knows.
DO $$
BEGIN
    IF EXISTS (SELECT FROM events) THEN
        RAISE EXCEPTION 'The log of this database holds lines that were kept without a digest, and a digest given to them now would vouch for nothing: begin the log again on a new, empty database. The board''s tables are left as they were.'
            USING ERRCODE = 'UD001';
    END IF;
END
$$;

-- The digest of the newest line is kept in its own row and nowhere else: a unit reads it
-- there, by the number that the organisation's head says, once it holds the head. A line
-- names no digest before it where, and only where, it is its organisation's first. A salt
-- that is blanked with a line's words is sixteen zero bytes, a value like any other.
ALTER TABLE events
    ADD COLUMN prev bytea,
    ADD COLUMN digest bytea NOT NULL,
    ADD COLUMN salt bytea NOT NULL,
    ADD CONSTRAINT events_prev_check CHECK (octet_length(prev) = 32),
    ADD CONSTRAINT events_digest_check CHECK (octet_length(digest) = 32),
    ADD CONSTRAINT events_salt_check CHECK (octet_length(salt) = 16),
    ADD CONSTRAINT events_first_check CHECK ((prev IS NULL) = (seq = 1));
