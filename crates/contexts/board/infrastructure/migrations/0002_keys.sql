-- SPDX-License-Identifier: Apache-2.0
-- The commands' keys.

-- Each key that an actor gave a command, with the card that the command was sent to,
-- the command as it was sent and what it was answered, each the text of its JSON, as it was written, and the time of the unit
-- that kept them. A unit locks a key before it reads its row, by a lock of the unit's
-- own that is named by the actor and the key, so that two units of one key take turns.
-- No row is ever dropped.
CREATE TABLE keys (
    actor uuid NOT NULL,
    key text NOT NULL,
    card uuid NOT NULL,
    command text NOT NULL,
    receipt text NOT NULL,
    at timestamptz NOT NULL,
    PRIMARY KEY (actor, key)
);
