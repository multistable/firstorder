-- SPDX-License-Identifier: Apache-2.0
-- An actor of its own kind: the platform, the program acting for itself.

-- Each actor is of a kind: a person, by their address, or the platform, which has
-- none. An install keeps at most one platform, by the index below.
ALTER TABLE actors
    ADD COLUMN kind text NOT NULL DEFAULT 'person' CHECK (kind IN ('person', 'platform')),
    ALTER COLUMN email DROP NOT NULL,
    ADD CONSTRAINT actors_a_person_has_an_address CHECK ((kind = 'person') = (email IS NOT NULL));

-- The default stays, so that the release before this one, whose insert names no kind,
-- still keeps a person on a database that this one migrated; a later release drops it.

-- The one platform of the install.
CREATE UNIQUE INDEX actors_one_platform ON actors (kind) WHERE kind = 'platform';
