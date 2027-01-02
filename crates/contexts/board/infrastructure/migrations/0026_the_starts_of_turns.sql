-- SPDX-License-Identifier: Apache-2.0
-- The lines that start a turn, by their organisation, so that whether an organisation ever
-- began one is read from its own starts alone, and never from its whole log: of an
-- organisation that began none, that is a look that finds nothing, however long its log is.
--
-- One line of a log starts a turn, and no other line of that turn is here, so the index
-- holds an entry for each turn. A unit that starts a turn writes one more entry; a unit that
-- writes any other line writes none. A statement is read by this index where it asks the
-- condition below as it is written here.
CREATE INDEX events_turns_started ON events (org) WHERE kind = 'turn.started';
