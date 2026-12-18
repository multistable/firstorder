# A change

How a word, a law or a stated behaviour changes: the page first. Open this when you change what a page states, add or drop a law, find that the code and a page disagree, or touch the contexts, their order or the table of the words that change meaning.

## The order

**Where a change brings a word, a law, or a behaviour that a page states, its order is the page, then its tests, then the code, and one pull request holds all three,** so that the code is written to a statement and tested against it, and the page never trails what the program does.

1. **The page.** Write the statement, and give each word that it brings its place: [`a-page.md`](a-page.md) and [`a-word.md`](a-word.md).
2. **Its tests.** Give each statement at least one input, with the exact answer that the page gives it, written out in the test: [`form.md`](../../writing-tests/references/form.md#the-exact-value-and-where-it-comes-from) of `writing-tests`. Run them, and see them fail.
3. **The code,** until the tests pass.
4. **What holds it.** Name the test beside the statement, after you have opened the test: under the law itself on a context's page, and in the last section of the page of an area.

A law that lands with no test promises what nothing checks. Where a statement is held by review alone, the page says so, in the words "held by review".

Held by review.

## A behaviour and its page change together

**A change to a behaviour that a page states, which leaves the page as it was, is a fault, and so is a law that no code and no test follow,** so that the page and the program never say two things.

| The change | What it is |
|---|---|
| the program does otherwise than a statement says | a broken promise: mend the code, or change the statement, its tests and what holds it in the same change |
| a law is added or changed, and no test holds it | a promise that nothing checks: write its test, or take the law out |
| the code and a value that its test takes from a page change together, and the page does not | a test that was moved to follow the code: the page changes first, or the code is wrong |

When you find that the code and a page disagree, and the difference is not your change, mend neither in passing. Report it: which statement, which input, and what the program gives. The page is what a reader was promised, so the code is mended to it unless the page is wrong, and a wrong page changes with its tests, in a change that says so.

Held by review.

## A statement that no longer holds

**A statement stops promising in the change that stops holding it,** so that the page is never wider than what is held.

- Its number is not given to another statement, and the statements after it keep theirs. Where another statement of its section follows it, it stays at its number as one line that says where its matter went.
- Its row leaves the section that names what holds each statement, or changes with it.
- The test that held it goes or changes in the same change, and a commit says why, with the trailer that TEST-016 asks for: [`changing-a-test.md`](../../writing-tests/references/changing-a-test.md) of `writing-tests`.

Held by review, for the page; by TEST-016, for its test.

## The contexts, their order and the word table

**The contexts, their order and the table of the words that change meaning are changed only in a pull request of their own,** which the maintainer approves, so that no change of code moves a word in passing.

- [`docs/spec/contexts.md`](../../../../docs/spec/contexts.md) says what [`crates/map.toml`](../../../../crates/map.toml) says of the contexts and their order. The two change together. Where they differ the map holds, since MAP-001 holds every crate to it, and the page is mended.
- The program's own list of contexts, in `crates/wire`, changes in the same pull request: the test `the_answer_and_the_map_agree` fails until it does.
- A context is earned where a word changes meaning, and never made by splitting code: statement 1.2 of the page.
- Such a change gets a record of its decision: [`docs/decisions/README.md`](../../../../docs/decisions/README.md) gives its form.

Held by MAP-001, for what a crate may import; by the test `the_answer_and_the_map_agree`, for the program's list against the map; and by review, for the page against the map and for the pull request of its own.

## A published shape

A shape that leaves the program is stated by its type in `crates/wire`, and by the schema that the type writes, under [`schemas/`](../../../../schemas/describe.json). A change to one follows the same order: the statement, where a page has one; the type; `cargo xtask gen`, which writes the schema; and then the code that fills the shape. A published shape only grows, so a field or a known value that a change takes away is refused.

Held by the check `gen`, for a schema that is not what its type writes, and by OUT-003, for a shape that lost something.

## A decision

A change of meaning that a later reader will ask "why" about gets a record: a word that changes its meaning or its owner, a published shape that breaks, a context, a row or a layer that is added, dropped or moved. The record says why, once. The page says what holds now, and holds none of the reasoning's history. [`docs/decisions/README.md`](../../../../docs/decisions/README.md) says when a decision gets a record, and its form.

Held by review.
