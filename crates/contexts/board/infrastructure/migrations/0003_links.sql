-- SPDX-License-Identifier: Apache-2.0
-- The links that the cards hold.

-- Each link that a card holds, as the card's lines fold: the unit that writes its
-- `link.added` keeps its row, and the unit that writes its `link.removed` drops it, so
-- the rows are those of what units kept. `form` and `locator` are its target as a line
-- writes it: the locator's text, or the text of its JSON where it is no text. A replay
-- folds each card's links from its lines and compares them with these rows. One address
-- may be the target of several links, on one card or on several, so the index over the
-- target is not unique.
CREATE TABLE links (
    card uuid NOT NULL REFERENCES cards (id),
    link uuid NOT NULL,
    form text NOT NULL,
    locator text NOT NULL,
    PRIMARY KEY (card, link)
);

CREATE INDEX links_target ON links (form, locator);
