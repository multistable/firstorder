-- SPDX-License-Identifier: Apache-2.0
-- A line of an organisation's log may name no card, as a line about the organisation
-- does, and every line says its board: the board of the card that it is about, and none
-- for a line that names no card and no board's object. So a reader of the log filters
-- it by board with no join.

-- A line that names no card has no revision of a card either, and its spot is both or
-- neither.
ALTER TABLE events
    ALTER COLUMN card DROP NOT NULL,
    ALTER COLUMN revision DROP NOT NULL,
    ADD COLUMN board text;

-- Every line kept before is on a card, whose row says its board: a card never moves to
-- another board, so the board that its row says now is the one that it had when each of
-- its lines was written.
UPDATE events SET board = cards.board
FROM cards
WHERE cards.org = events.org AND cards.id = events.card;

-- A line on a card names a board, and a line names a revision where, and only where, it
-- names a card. The board takes no foreign key: a line's board is its card's, which the
-- card's own key holds to a kept board, and a key on it would have each line share-lock
-- its board's row after the head, against the order in which a unit takes its locks, so
-- that a unit that writes a line and one that creates a card on its board would wait on
-- each other.
ALTER TABLE events
    ADD CONSTRAINT events_spot_check CHECK ((card IS NULL) = (revision IS NULL)),
    ADD CONSTRAINT events_board_check CHECK (card IS NULL OR board IS NOT NULL);
