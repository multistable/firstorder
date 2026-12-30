-- SPDX-License-Identifier: Apache-2.0
-- What a list of cards tells of each card, and is narrowed and ordered by, kept in the
-- card's row, so that a list folds no card.

-- Each column is what the card's lines fold into, and the unit that writes a line writes
-- the columns of its card with it; a replay folds each card's from its lines and compares
-- them with these. `created` is the number of the line that created the card, `since` the
-- time of its last line that gave it another role than it had, and `open` whether it is
-- neither done nor dropped. The title, the type, the role and the holder are kept as the
-- text of their JSON, as a line writes them, as a link's locator is: so a null character,
-- which a text cannot hold, is kept as its escape, and a role or a holder of a newer
-- program is kept whole. A tag's id is a slug, which its text holds.
--
-- A row holds none of them where no unit has written them yet. The program that brings
-- this migration fills the rows that it finds, each from its card's lines, as it ends its
-- run of the migrations. A card that the release before writes after that keeps its
-- columns as they were, or none where it created the card, until its next line: a list
-- tells it so, or not at all, and a replay names it. Only a release that runs beside this
-- one meets it, and none after.
ALTER TABLE cards
    ADD COLUMN created bigint,
    ADD COLUMN title text,
    ADD COLUMN type text,
    ADD COLUMN role text,
    ADD COLUMN since timestamptz,
    ADD COLUMN holder text,
    ADD COLUMN owner uuid,
    ADD COLUMN reporter uuid,
    ADD COLUMN engineer uuid,
    ADD COLUMN tags text[],
    ADD COLUMN open boolean;

-- The orders in which a list reads the open cards of an organisation, the newest first:
-- every one, those of a board's column, those of an owner and those that one holds. The
-- second holds `since` too, so that it alone can answer how many cards stand in each
-- column and since when the oldest does. What no index holds, a type, a tag and a guest's
-- own cards, is judged of each card that another gives: an index over the tags would serve
-- no caller, since the operator that asks whether an array holds a value is not one that
-- Postgres runs before it has applied the row rule.
CREATE INDEX cards_listed ON cards (org, created DESC) WHERE open;
CREATE INDEX cards_listed_by_column ON cards (org, board, role, created DESC)
    INCLUDE (since) WHERE open;
CREATE INDEX cards_listed_by_owner ON cards (org, owner, created DESC) WHERE open;
CREATE INDEX cards_listed_by_holder ON cards (org, holder, created DESC) WHERE open;
