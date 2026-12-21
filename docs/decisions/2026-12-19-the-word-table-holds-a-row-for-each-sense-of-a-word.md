# The word table holds a row for each sense of a word, with the part that states it

Status: replaced by 2026-12-21-the-word-table-points-at-each-parts-term.md

## Context

Section 4 of [`docs/spec/contexts.md`](../spec/contexts.md) is the table of the words that change meaning. It held one row for a word: its meanings side by side in one cell, and in another which context owns which. Since [each context keeps its own sense of a word](2026-12-19-each-context-keeps-its-own-sense-of-a-word.md), a sense is its part's, and a reader who meets a word needs that part's `## Language`. A row of that form linked none. The table also held the contexts' words and the map's alone, while five words are stated in a sense of their own by more than one part, and some of those parts are no context: **role**, **effect**, **driver**, **rule** and **record**.

## Decision

The table holds a row for each sense of a word: the word, the part that states it, and what it means there. It lists every word whose meaning changes from one part to the next, whether those parts are contexts or not, and each word that one part says in place of another's. A word with one sense everywhere is stated in its part's `## Language` alone. The rule's home is [`a-word.md`](../../.agents/skills/writing-the-specification/references/a-word.md#one-word-two-meanings).

## Alternatives

- **One row for a word, its meanings side by side.** Refused: such a row cannot link the part that states each sense, and a third sense, as effect has, no longer fits a cell.
- **The contexts' words and the map's alone,** as far as statement 1.4 of the page reaches. Refused: a reader looks up a word, not a kind of part. The commands' **effect** and the tools' **check** meet a context's word in the same texts, and a table that holds some of a word's senses leaves its reader with the wrong one.

## Consequences

- A part that states a second sense of a word owes the table a row for it, in a pull request of its own, as [`a-change.md`](../../.agents/skills/writing-the-specification/references/a-change.md#the-contexts-their-order-and-the-word-table) asks. Held by review, as section 6 of the page says.
- Statement 1.4 keeps its reach and stays true: the table lists every word that it speaks of, and others.
- The table grows by a row for each such sense.
