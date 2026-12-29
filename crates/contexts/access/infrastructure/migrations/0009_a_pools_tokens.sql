-- SPDX-License-Identifier: Apache-2.0
-- A token is an actor's or a pool's: a row names one of the two, as its type says.

-- A pool's token names its pool by the pool's id, and no actor, since a pool acts as nobody.
-- Access keeps no pool, so the column refers to no table: whoever keeps a pool's token
-- answers for there being that pool. `kind`, which keeps its first name, takes the type's
-- word. The rows kept before this one are laptops', and each has its actor, so each passes
-- the checks. The release before this one keeps and reads laptops' rows as it did: it names
-- no pool where it keeps a row, and it refuses a pool's token as one that does not read.
ALTER TABLE tokens
    ADD COLUMN pool text,
    ALTER COLUMN actor DROP NOT NULL,
    DROP CONSTRAINT tokens_kind_check,
    ADD CONSTRAINT tokens_kind_check CHECK (kind IN ('laptop', 'pool')),
    ADD CONSTRAINT tokens_bearer_check CHECK (
        (kind = 'laptop' AND actor IS NOT NULL AND pool IS NULL)
        OR (kind = 'pool' AND actor IS NULL AND pool IS NOT NULL)
    );
