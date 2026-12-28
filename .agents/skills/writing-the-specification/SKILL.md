---
name: writing-the-specification
description: "How a word, a law and a stated behaviour enter the public specification before the code: the order of a change (the page, its tests, the code), the form of a context's page and of the page of an area, the four parts of a context's words, how one word with two meanings is settled, and how a statement names what holds it. Use when you name a type, a field or a command, add or change a statement, a word or a law under docs/spec, or find that the code and a page disagree."
---

# Writing the specification

How a word, a law and a stated behaviour enter the public specification before the code. This file is an index: what to do before you change what a page states, which reference to open, and each rule in one line with what holds it.

The specification is the pages of [`docs/spec/`](../../../docs/spec/contexts.md). [`docs/AGENTS.md`](../../../docs/AGENTS.md), the hub of that folder, states the rules of a page in one line each, and this skill is their long form.

## Before you change what a page states

1. **Ask whether the change brings a word.** A type, a field, a command and a concept each have a name, and the name is a word that its part states, or becomes one first: a context on its page, and a part that is no context in its hub, its `AGENTS.md`: [`a-word.md`](references/a-word.md).
2. **Search before you coin:** the `## Language` of the contexts' pages and of the hubs, and the table of the words that change meaning.
3. **Find the page and the statement.** A behaviour that a page states changes there first. A law enters its context's page with the test that holds it.
4. **Write the statement in the page's form:** [`a-page.md`](references/a-page.md).
5. **Write its tests,** with the exact value that the page gives, and see them fail. Then write the code: [`a-change.md`](references/a-change.md).
6. **Name what holds it,** after you have opened the test.
7. **Run `cargo xtask verify`.**

All seven are one pull request. A change to the contexts, their order or the table of the words that change meaning is a pull request of its own.

## Which reference to open

| You are about to | Open |
|---|---|
| add or change a statement, a row of a table, a law or an example; say what a page does not state; start a page | [`a-page.md`](references/a-page.md) |
| name something; use a word of another context; fill one of the four parts of `## Language`; settle a word that means two things | [`a-word.md`](references/a-word.md) |
| change a behaviour that a page states; drop a statement; change the contexts or their order; change a published shape | [`a-change.md`](references/a-change.md) |
| find that the code and a page disagree | [`a-change.md`](references/a-change.md#a-behaviour-and-its-page-change-together) |
| write down why a decision was made | [`docs/decisions/README.md`](../../../docs/decisions/README.md) |

## The rules, each in one line

[`a-page.md`](references/a-page.md):

| Rule | Held by |
|---|---|
| A page states what the program is and does, in public words, as it holds now | review |
| A statement is one numbered item of a section, on one matter, or one row of a table, and its number never names a second | review |
| A law is a statement of a context's page that code keeps and a named test holds, and it enters the page in the change that brings both | review |
| The page of an area says what it does not state, and its last section names what holds each statement | review |
| An example on a page runs | review |
| A page cites only what is in this repository | review |

[`a-word.md`](references/a-word.md):

| Rule | Held by |
|---|---|
| A word is stated in the `## Language` of the part that uses it before the code says it: a context's on its page, which a hub reads and never restates, and a part that is no context's in its hub | review |
| A context's page states its words in four parts: what it owns, what it reads from below, where it translates, and what it never says | review |
| A word has one meaning inside a context, and each context keeps its own sense of a word that another also uses | review |
| A word of a page is the name of its type, and a word that a page never says is in no name | review |

[`a-change.md`](references/a-change.md):

| Rule | Held by |
|---|---|
| Where a change brings a word, a law, or a behaviour that a page states, its order is the page, its tests, then the code, in one pull request | review |
| A behaviour that a page states and its page change together | review |
| A statement stops promising in the change that stops holding it, and stays at its number as one line | review; TEST-016, for its test |
| The contexts, their order and the table of the words that change meaning change only in a pull request of their own, and the page of the contexts says what the map says | MAP-001; the test `the_answer_and_the_map_agree`; review |
| A published shape is stated by its type and by the schema that the type writes, and "a published shape only grows" holds of every change that names the file in no [`Shape-Change` trailer](../writing-tests/references/changing-a-test.md#a-published-shape-that-narrows-says-why) | the check `gen`; OUT-003 |

## Pointers

- [`docs/spec/contexts.md`](../../../docs/spec/contexts.md): the page of an area, with its numbered statements and what holds each
- [`docs/spec/landing.md`](../../../docs/spec/landing.md): a context's page, with the four parts of its words
- [`docs/AGENTS.md`](../../../docs/AGENTS.md): the rules of a page, and the words specification, page, statement, law and record
- [`crates/AGENTS.md`](../../../crates/AGENTS.md), [`crates/cli/cli/AGENTS.md`](../../../crates/cli/cli/AGENTS.md), [`crates/wire/AGENTS.md`](../../../crates/wire/AGENTS.md) and [`tools/AGENTS.md`](../../../tools/AGENTS.md): hubs of parts that are no context, each with its words. There are others, and [`a-word.md`](references/a-word.md#its-home-first) says how a hub is told to be one
- [`crates/map.toml`](../../../crates/map.toml): the contexts and their order, which the page of the contexts says again
- [`writing-tests`](../writing-tests/SKILL.md): how a statement's tests are written, and how a named test is opened
- [`architecture`](../architecture/SKILL.md): where the code of a context goes
- [`REVIEW.md`](../../../REVIEW.md): what a review reports of a change: among the rest, a name with no home, and a behaviour apart from its page
