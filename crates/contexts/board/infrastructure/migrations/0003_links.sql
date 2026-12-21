-- SPDX-License-Identifier: Apache-2.0
-- The links that the cards hold.

-- Each link that a card holds, as the card's lines fold: the unit that writes its
-- `link.added` keeps its row, and the unit that writes its `link.removed` drops it, so
-- the rows are those of what units kept. `form` and `locator` are its target as a line
-- writes it, the locator as the text of its JSON for every form, so that a null
-- character, which a text cannot hold, is kept as its escape. A replay folds each card's
-- links from its lines and compares them with these rows. The index over the target is
-- a hash of the locator, since a btree bounds the length of what it holds and a hash
-- does not, so that an address of any length is kept; a lookup judges the form on the
-- rows that it finds. One address may be the target of several links, on one card or
-- on several, so the index is not unique.
CREATE TABLE links (
    card uuid NOT NULL REFERENCES cards (id),
    link uuid NOT NULL,
    form text NOT NULL,
    locator text NOT NULL,
    PRIMARY KEY (card, link)
);

CREATE INDEX links_target ON links USING hash (locator);
