-- SPDX-License-Identifier: Apache-2.0
-- The board's tables, each kept by its organisation: the organisation first in every key,
-- and a head for each organisation.

-- Each row is its organisation's. Every program before this one serves one organisation,
-- `local`, so each row that one of them kept is `local`'s. The release before this one
-- names no organisation where it keeps a row; a later release drops the default.
ALTER TABLE boards ADD COLUMN org text COLLATE "C" NOT NULL DEFAULT 'local';
ALTER TABLE cards ADD COLUMN org text COLLATE "C" NOT NULL DEFAULT 'local';
ALTER TABLE events ADD COLUMN org text COLLATE "C" NOT NULL DEFAULT 'local';
ALTER TABLE head ADD COLUMN org text COLLATE "C" NOT NULL DEFAULT 'local';
ALTER TABLE policies ADD COLUMN org text COLLATE "C" NOT NULL DEFAULT 'local';
ALTER TABLE keys ADD COLUMN org text COLLATE "C" NOT NULL DEFAULT 'local';
ALTER TABLE links ADD COLUMN org text COLLATE "C" NOT NULL DEFAULT 'local';

-- The organisation comes first in every key, so that no key reaches into another
-- organisation's rows and none tells one organisation of another's values: a board's id,
-- a card's id and a card's number on its board, a line's `seq` and its card's revision, a
-- policy's number, an actor's command key and a card's link are each unique in their
-- organisation, and a card names a board, and a line and a link a card, of their own
-- organisation. The release before this one keeps a receipt, a policy's boards and a link
-- by the keys that this replaces, so it no longer keeps them on a database that this one
-- migrated. The index over a link's target is a hash, which holds one column, so it stays
-- over the locator, and a lookup names the organisation beside it.
ALTER TABLE cards DROP CONSTRAINT cards_board_fkey;
ALTER TABLE events DROP CONSTRAINT events_card_fkey;
ALTER TABLE links DROP CONSTRAINT links_card_fkey;
ALTER TABLE boards
    DROP CONSTRAINT boards_pkey,
    ADD CONSTRAINT boards_pkey PRIMARY KEY (org, id);
ALTER TABLE cards
    DROP CONSTRAINT cards_pkey,
    DROP CONSTRAINT cards_board_number_key,
    ADD CONSTRAINT cards_pkey PRIMARY KEY (org, id),
    ADD CONSTRAINT cards_board_number_key UNIQUE (org, board, number),
    ADD CONSTRAINT cards_board_fkey FOREIGN KEY (org, board) REFERENCES boards (org, id);
ALTER TABLE events
    DROP CONSTRAINT events_pkey,
    DROP CONSTRAINT events_card_revision_key,
    ADD CONSTRAINT events_pkey PRIMARY KEY (org, seq),
    ADD CONSTRAINT events_card_revision_key UNIQUE (org, card, revision),
    ADD CONSTRAINT events_card_fkey FOREIGN KEY (org, card) REFERENCES cards (org, id);
ALTER TABLE policies
    DROP CONSTRAINT policies_pkey,
    ADD CONSTRAINT policies_pkey PRIMARY KEY (org, number);
ALTER TABLE keys
    DROP CONSTRAINT keys_pkey,
    ADD CONSTRAINT keys_pkey PRIMARY KEY (org, actor, key);
ALTER TABLE links
    DROP CONSTRAINT links_pkey,
    ADD CONSTRAINT links_pkey PRIMARY KEY (org, card, link),
    ADD CONSTRAINT links_card_fkey FOREIGN KEY (org, card) REFERENCES cards (org, id);

-- The head: the `seq` of an organisation's last kept line, one row for each organisation,
-- which a unit that writes lines holds until it finishes, so that one organisation's lines
-- wait for no other's. An organisation with no row stands at 0, and the unit that writes
-- its first line makes its row. The one row that a database kept until now is `local`'s,
-- and stays: the release before this one moves the head with no organisation named, which
-- holds while that row is the only one.
ALTER TABLE head DROP COLUMN one;
ALTER TABLE head ADD CONSTRAINT head_pkey PRIMARY KEY (org);
