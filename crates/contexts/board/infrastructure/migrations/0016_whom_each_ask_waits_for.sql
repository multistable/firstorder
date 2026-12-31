-- SPDX-License-Identifier: Apache-2.0
-- Which asks of each card wait for an answer, and for whom, kept in the card's row, so
-- that the list of the asks that wait for one person folds no card.

-- `asks` holds each ask of the card that is not settled, in the order of the lines that
-- put them: the number of that line, and the actors whom the ask waits for as the card
-- stands, by their ids, which the domain says. It is kept as the text of its JSON, as the
-- title and the role beside it are:
--
--     [{"line":12,"for":["00000000-0000-0000-0000-000000000003"]}]
--
-- It holds no word of an ask. What an ask says is read from its line each time, so that
-- words that are taken out of the line are nowhere else.
--
-- The unit that writes a line writes this column with those that a list of cards reads,
-- and leaves it as it leaves them; a replay compares it as it compares them; and a row
-- that holds none is filled as theirs is, once the migrations of a run are kept. So a
-- card that a release before this one writes on, beside this one or once it is rolled
-- back, keeps what its row held until a later line of this release: an ask that was put
-- meanwhile is in no list, and one that was settled meanwhile still is. A card that such
-- a release creates has none of its asks in a list until its row is filled.
ALTER TABLE cards ADD COLUMN asks text;

-- The open cards of an organisation that hold an ask which waits: few, where the open
-- cards are many. A list of asks reads each of them, and judges there whom each waits
-- for, since the operator that asks whether a list of names holds one is not one that
-- Postgres runs before it has applied the row rule. A statement is read by this index
-- where it asks the condition below as it is written here.
CREATE INDEX cards_asking ON cards (org) WHERE open AND asks <> '[]';
