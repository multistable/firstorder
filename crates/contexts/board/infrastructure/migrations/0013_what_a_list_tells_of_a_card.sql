-- SPDX-License-Identifier: Apache-2.0
-- What a list of cards tells of each card, and is narrowed and ordered by, kept in the
-- card's row, so that a list folds no card.

-- Each column is what the card's lines fold into. The unit that writes a line writes the
-- columns of its card with it, but where the card holds a line that the program cannot
-- read, as a newer program's: then they stay as they are. A replay compares the columns
-- of each card that it folds with what the card's lines say. `created` is the number of
-- the line that created the card, `since` the time of its last line that gave it another
-- role than it had, or that created it, and `open` whether its lines leave it open, which
-- its role alone does not say: a card closed in a way that the program does not know
-- keeps the role that it stood in. The title, the type, the role and the holder are kept
-- as the text of their JSON, as a line writes them, as a link's locator is: so a null
-- character, which a text cannot hold, is kept as its escape, and a role or a holder of a
-- newer program is kept whole. A tag's id is a slug, which its text holds.
--
-- A row holds none of them where no unit has written them yet. The program that brings
-- this migration fills the rows that it finds so, each from its card's lines, once the
-- migrations of its run are kept, and leaves the row of a card that holds a line that it
-- cannot read; and so does each run after it, of this release or a later one. A card
-- whose columns are written, and that a release before this one then writes on, keeps
-- them as they were until this release, or a later one, writes the card's next line, and
-- no run of the migrations writes them again: a list goes by them, and a replay names it
-- where its lines say otherwise. A card that such a release creates has none until then,
-- or until a later run fills its row: no list tells it, and a replay names it. Such a
-- release may write while it runs beside this one, or once this one is rolled back.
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
-- column and since when the oldest does. What none of them gives, the cards of a type,
-- those with a tag and a guest's own, is judged of each card that an index gives, one of
-- these or that of a board's numbers: an index over the tags would serve no caller, since
-- the operator that asks whether an array holds a value is not one that Postgres runs
-- before it has applied the row rule.
CREATE INDEX cards_listed ON cards (org, created DESC) WHERE open;
CREATE INDEX cards_listed_by_column ON cards (org, board, role, created DESC)
    INCLUDE (since) WHERE open;
CREATE INDEX cards_listed_by_owner ON cards (org, owner, created DESC) WHERE open;
CREATE INDEX cards_listed_by_holder ON cards (org, holder, created DESC) WHERE open;
