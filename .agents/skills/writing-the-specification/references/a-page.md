# A page

How a page of the specification is written. Open this before you add or change a statement, a row of a table, a law or an example, and before you start a page.

The specification is the pages of [`docs/spec/`](../../../../docs/spec/contexts.md). There are two forms: a context's page, as [`docs/spec/landing.md`](../../../../docs/spec/landing.md) is, and the page of an area, as [`docs/spec/contexts.md`](../../../../docs/spec/contexts.md) is. Open the one of the form that you write, and match it.

## What a page states

**A page states what the program is and does, in public words, as it holds now,** so that a reader of the repository needs nothing beside it, and never reads a promise for a fact.

- **In the present tense, as a fact:** "A context may use the contexts below it, and never one above it." A permission is written with "may".
- **As it holds now.** A page holds no date, no history and no plan. What is not there is not stated, but where a reader would else think it there, and then as a plain fact of today, or as the next item says where it is designed; or the page says that it states none.
- **What is designed and not built, in one form,** where a reader would else take it for what runs: a sentence that says "designed", with what runs today beside it, or, where several pages would say it, the one place that does, and never a promise or a date. It stands in the word's entry or the law's item that it bears on. Exemplar: the entry **database role** of [`docs/spec/access.md`](../../../../docs/spec/access.md#language), where "designed and not built" is followed by the file that says what the program does today. What is built and tested, and that nothing uses yet, is no such case: the page says that as a plain fact of today, without "designed", as law 24 of [`docs/spec/flow.md`](../../../../docs/spec/flow.md#laws) does: "No program calls `allowance` yet."
- **What a reader can observe or rely on:** a word and its meaning, an order, what a command answers, a bound. How the code does it, no page states: a page names no function and no type as the place of a behaviour.
- **With the reason, where a reader needs it to apply the statement:** "access stands at the bottom, because every other context of the work asks it".

Held by review.

## A context's page

A context has one page, `docs/spec/<context>.md`, named as [`crates/map.toml`](../../../../crates/map.toml) spells the context. It has three parts, in this order:

1. **The first paragraph:** the map's own sentence of the context; whether it is a core context or a generic one; and where it stands among the contexts, with the ones that it may use.
2. **`## Language`:** the context's words, in four parts: [`a-word.md`](a-word.md).
3. **`## Laws`:** what a law is, and the laws that the page states.

A context's page has no numbered sections: a word is cited by itself, and a law by its number.

## The page of an area

The page of an area states one thing that runs across contexts, or that belongs to none: the contexts and their order are one. Its file is `docs/spec/<area>.md`, and its title is the area as a noun.

1. **The first paragraph** says what the page states.
2. **Numbered sections,** each of numbered statements or of one table.
3. **The last two sections:** what the page does not state, and what holds the page.

## A statement

**A statement is one numbered item of a section, on one matter, most often one sentence, or one row of a table,** so that it is cited, held and removed alone.

- **A section has a number, and its statements theirs.** The second statement of section 3 is cited `3.2`.
- **A number names one statement, and never a second.** The pages cite it, and so do the hubs, each folder's `AGENTS.md`. So a statement that goes stays at its number as one line, the last of its section too, and a new statement is added last in its section, never between two: [`a-change.md`](a-change.md#a-statement-that-no-longer-holds).
- **One matter to a statement.** An item on two is two statements.
- **A table is for members that have the same parts:** the contexts, the words that change meaning. Each row is a statement.
- **A statement is one that could be shown false.** If you cannot name what a reader would see where it did not hold, it states nothing: say what the reader would see.

Exemplar: section 3 of [`docs/spec/contexts.md`](../../../../docs/spec/contexts.md), six statements, each with its reason where it needs one.

Held by review.

## A law

**A law is a statement of a context's page that code keeps and a named test holds. It enters the page in the change that brings both,** so that no page promises what nothing holds.

- A law is one numbered item under `## Laws`, on one matter, as any statement is: its number, its sentence or sentences, and then "Held by", with the name of each test that holds it and the test's file:

  ```markdown
  1. <The law, in the present tense.> Held by `<the_name_of_its_test>`, in [`<the test's file>`](<the way to it from the page>).
  ```

- Open the test before you name it, and ask whether it would fail if the law were false: [`planted-faults.md`](../../writing-tests/references/planted-faults.md#a-named-test-is-opened) of `writing-tests`.
- What code does not keep is no law: it is not written down as one, however sure the design is. A sentence in a law's item on what is designed and not built, in the form [above](#what-a-page-states), is no part of the law, and "Held by" names no test for it. A law that code keeps, and that nothing uses yet, is a law as any other: its item says so, and "Held by" names its tests.
- When the first law enters a page, the sentence that says the page states none goes.

Exemplar: law 16 of [`docs/spec/access.md`](../../../../docs/spec/access.md#laws).

Held by review.

## What a page does not state, and what holds it

**The page of an area says what it does not state, under its own heading,** so that a reader knows where else to look, and takes no silence for a promise. Each item names where the thing is stated.

**Its last section names what holds each statement: a rule by its id, a test by its name, or review,** one row for each statement or for each group that one thing holds. A row that names a test is written after the test was opened. When a test that a row names is moved or renamed, the row changes in the same change.

Exemplar: sections 5 and 6 of [`docs/spec/contexts.md`](../../../../docs/spec/contexts.md).

Held by review.

## An example

**An example on a page runs.** A command line on a page is one that the program takes, and a line of output is copied from a test that writes it out whole, never typed.

Held by review.

## Only the repository

**A page cites only what is in this repository,** so that every citation resolves, and the page is read with nothing beside it.

A file is cited by its path, with a link. A public standard is named by its name. A page cites no document, no discussion and no issue from outside, and defines what it needs in its own words.

Held by review.

## Starting a page

A page starts with the first statement that something holds, never as an outline of what is to come. The change that adds it adds its line under `## Map` of [`docs/AGENTS.md`](../../../../docs/AGENTS.md), where the pages are listed.

A context is added only with [`crates/map.toml`](../../../../crates/map.toml): [`a-change.md`](a-change.md#the-contexts-their-order-and-the-word-table) says what that change owes.
