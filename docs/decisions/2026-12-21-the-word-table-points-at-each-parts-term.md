# The word table points at each part's term, restates no meaning and claims no completeness

Status: accepted

## Context

Section 4 of [`docs/spec/contexts.md`](../spec/contexts.md) is the table of the words that change meaning. By [the record of 19 December](2026-12-19-the-word-table-holds-a-row-for-each-sense-of-a-word.md) it held a row for each sense of a word, with what the word means in that part, and statement 1.4 of the page said that it lists every such word.

Three facts. What they say of the tree shows in this repository; what they say of the sweep and of its reads shows in the pull request that carries this record, whose earlier commits hold the swept table:

- **Nothing holds the table complete.** Section 6 of the page says that review holds it, and no rule reads it: WORD-002 and WORD-003 read a `## Language`, and the page has none. A sweep of the whole tree for words with two senses took the table from 29 rows to 79. A whole read of that table found words that it lacked, and it grew to 89. A second whole read, made apart from the first, found others still. Plain words such as open, state, case and head have several senses across the parts, and no list says where they end.
- **A row's meaning is a copy, and copies went stale.** Each part states its words in its own `## Language`, and section 5 of the page says that a context's words are stated on its page and restated nowhere. The table restated them. Of the 29 rows that `main` held at `a6c944b`, two were no longer true of their parts: access's kind said "kind alone means this one", where access's page states two kinds; and landing's status said "on a pull", where landing's page says on a pull or on a commit. Of the 60 rows that the pull request added, a read found three that said more than, or other than, the part that they named, and one that left out half of its part's sense.
- **The cost comes back with every change.** A part that states a second sense of a word owed the table a row, and the page is a held path, so each such row owed the records of two readers, as [`REVIEW.md`](../../REVIEW.md) says of one.

## Decision

The table is an aid to a reader, and it points.

- A row names a word, a part, and the term as that part states it, with a link to where it is stated. It may say which word of another part the term is said in place of. It restates no meaning.
- The table claims no completeness. A word with no row is read in its part's `## Language`, which stays the one place where a word's meaning is stated.
- The 29 rows that the table held on the day of this record stay, each as a pointer. None is added to make the table whole.
- From here on a word gains a row only once a reader has in fact taken one part's sense of it for another's, in a pull request of its own, which says where that happened, so that a reader of it can check. That a word has two senses earns it none.

The rule's home is [`a-word.md`](../../.agents/skills/writing-the-specification/references/a-word.md#one-word-two-meanings).

## Alternatives

- **Complete the table, and keep it complete.** Refused: no rule can say when it is complete, each read found a different set of words, and every later word would owe rows and reads for a claim that still could not be held.
- **Keep each row's meaning, and drop the claim alone.** Refused: the meanings are the copies that went stale, two of 29 before anyone looked.
- **Build the table from the `## Language` sections with a tool.** Refused: a part would have to mark each sense in a form that a tool reads, which is a second mechanism for what a link already gives a reader, and for what WORD-002 and WORD-003 already hold of each `## Language`.
- **Drop the table.** Refused: a reader who meets role, kind or status in a text that speaks of two parts needs one place that says which part states which term, and which word a part says in place of another's. Each part's Never says states its own half of that, and no page states both.

## Consequences

- This record replaces [the record of 19 December](2026-12-19-the-word-table-holds-a-row-for-each-sense-of-a-word.md).
- A reader who wants a meaning follows a link to the part that states it: one step more than before.
- Words with two senses stand in the tree with no row. A text that speaks of both senses of such a word tells them apart as [`a-word.md`](../../.agents/skills/writing-the-specification/references/a-word.md#one-word-two-meanings) says, by a qualifier, by another word or by naming the part.
- Statement 1.4 of the page no longer says that the table lists every such word.
- Held by review, as section 6 of the page says; GUIDE-001 holds the table's links.
