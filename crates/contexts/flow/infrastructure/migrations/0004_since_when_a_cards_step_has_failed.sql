-- SPDX-License-Identifier: Apache-2.0
-- Since when a card's step has failed without a success, beside when the card is next
-- due: none while its last look and advance succeeded. It is one time, and no count of
-- failures, since how long the card has been failing says alone when it is tried again.

-- The table still holds an organisation, ids and times alone, so that the platform's
-- database role may read every organisation's, and its row rule and its grants are the
-- whole table's, so that they hold of this column too.
ALTER TABLE runs ADD COLUMN failing_since timestamptz;
