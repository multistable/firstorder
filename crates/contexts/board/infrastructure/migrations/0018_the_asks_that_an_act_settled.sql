-- SPDX-License-Identifier: Apache-2.0
-- Which asks wait on the cards that a release before kept, told again where an act on the
-- card may have settled one.

-- The number before this one, 0017, is another change's, which may be kept before this one
-- or after it: neither reads what the other writes, and a run keeps each that a database
-- lacks, so that one is missing here only until that change is.

-- This release has the act that an ask asked for settle it: a yes or a no to the card an
-- ask of an acceptance, and its check `signoff` one of a sign-off. No release before did,
-- so a row that one of them wrote may still say that such an ask waits, though the act is
-- in the card's lines. Which asks an act settles is the domain's to say, and no statement
-- folds a card. So this empties `asks`, and no other column, in the row of each card that
-- says that an ask waits and holds a line of one of the kinds that such an act is; and the
-- program fills them, as it fills those of a card that never held any, from the cards'
-- lines, once the migrations of the run are kept.
--
-- Between the two, none of the asks of such a card is in a list, and a replay names the
-- card. A run that stops there leaves them so until the next one fills them. And such a
-- card that holds a line which the program does not read is passed over by that run and by
-- each after it: its asks are in no list until a program reads the line.
--
-- This runs once. A release before that writes a line on a card that holds such an act
-- after it has run, whichever line it is, folds the card with no ask settled by the act,
-- and says in the row again that the ask waits. No run empties that row again: the ask is
-- in a list until this release or a later one writes the card's next line.
UPDATE cards SET asks = NULL
WHERE asks <> '[]' AND EXISTS (
    SELECT FROM events
    WHERE events.org = cards.org AND events.card = cards.id
        AND events.kind IN ('card.accepted', 'card.declined', 'card.moved', 'check.set')
);
