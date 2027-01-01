-- SPDX-License-Identifier: Apache-2.0
-- An effect that a consent owes, and no card: the binding of the installation that a member
-- of the organisation brought back from the forge.

-- Who owes a row's effect is one of two, by its id: the card, or the consent, which access
-- keeps in a table of its own. Each of them owes one of a kind at the most. The release
-- before this one owes an effect to a card alone, and reads no row of a kind that it does
-- not know, so that its engines may work while this runs and after it. What a consent says,
-- its code among it, is no column here, by the rule that the table was made with: the
-- platform's database role reads the row across organisations.
--
-- Each row that stands names its card, so both checks hold of it. The grants and the row
-- rule on the table are as they were: the platform's database role makes a row whole, and
-- no statement changes who owes one.
ALTER TABLE effects
    ALTER COLUMN card DROP NOT NULL,
    ADD COLUMN consent uuid,
    ADD CHECK (num_nonnulls(card, consent) = 1),
    ADD UNIQUE (org, consent, kind);
