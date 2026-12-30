-- SPDX-License-Identifier: Apache-2.0
-- An automation is an actor of its own kind, and shows a token of its own type.

-- An automation acts on its own account, so its row holds no address, as the platform's
-- holds none, which `actors_a_person_has_an_address` says already. The rows kept before
-- this one are a person's or the platform's, and each passes the check. The release before
-- this one keeps no automation, and reads none: it finds an actor by an address, or as the
-- platform.
ALTER TABLE actors
    DROP CONSTRAINT actors_kind_check,
    ADD CONSTRAINT actors_kind_check CHECK (kind IN ('person', 'platform', 'automation'));

-- An automation's token names its actor and no pool, as a laptop's does; that each is kept
-- for an actor of its own kind, the store reads as it keeps one. The rows kept before this
-- one pass the check as they did. The release before this one reads the text of such a
-- token as no token of ours, and so looks none up.
ALTER TABLE tokens
    DROP CONSTRAINT tokens_kind_check,
    ADD CONSTRAINT tokens_kind_check CHECK (
        (kind IN ('laptop', 'auto') AND actor IS NOT NULL AND pool IS NULL)
        OR (kind = 'pool' AND actor IS NULL AND pool IS NOT NULL)
    );
