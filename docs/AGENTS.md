The public prose: the specification's pages and the records of decisions.

A member that holds Markdown alone. No code depends on it; the code and the hubs, each folder's `AGENTS.md`, take a context's words from it.

## Rules

- **A word enters with its owner first: a context's word on that context's page, and a word of a part that is no context in that part's hub,** and the code and the other hubs that use it follow in the same change, so that a word has one definition: [`a-word.md`](../.agents/skills/writing-the-specification/references/a-word.md). Held by review.
- **A `## Language` has up to four parts, in this order:** Owns, Reads from, Translates at and Never says. A hub leaves out a part that has nothing to say; a context's page keeps the part, and says so in it. A context's hub repeats its page's words, so that a word has one definition: the page is their home, and holds where the two differ. Held by review.
- **A page states a law only with the test that holds it,** named in the same change, so that no page promises what nothing checks. Held by review.
- **[`spec/contexts.md`](spec/contexts.md) says what [`crates/map.toml`](../crates/map.toml) says of the contexts and their order.** Where the two differ the map holds, since MAP-001 holds every crate to it, and the page is mended. That the two agree is held by review.
- **The contexts, their order and the table of the words that change meaning are changed only in a pull request of their own,** which the maintainer approves, so that no change of code moves a word in passing. Held by review.
- **A page and a record cite only what is in this repository,** so that every citation resolves. Held by review.
- **A decision that a reader will ask "why" about gets a record,** in the form that [`decisions/README.md`](decisions/README.md) gives, so that the reason is written once, as of its day, and no reader has to ask. Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`spec/contexts.md`](spec/contexts.md): the four contexts, their order, and the words whose meaning changes from one to the next.
- [`spec/flow.md`](spec/flow.md), [`spec/landing.md`](spec/landing.md), [`spec/board.md`](spec/board.md) and [`spec/access.md`](spec/access.md): a page for each context, with its words.
- [`decisions/`](decisions/README.md): the records of decisions, each named for the day it was proposed and for what it decides.

## Language

Owns:

- **specification**: the pages of `spec/`, which state in public words what the program is and does.
- **page**: one file of `spec/`, on one context or on one area.
- **statement**: one numbered sentence of a page, or one row of its tables.
- **law**: a statement of a context's page that code keeps and a named test holds.
- **record**: one file of `decisions/`, which says why a decision was made.

Never says: lane and ledger, which no part of the program says; a name, a path or a title that is not in this repository.

## Commands

```sh
cargo test --package firstorder-wire the_answer_and_the_map_agree  # the program's own list of contexts against crates/map.toml, which spec/contexts.md restates
```

## Pointers

- [`spec/contexts.md`](spec/contexts.md), the page of the contexts: the four, their order and the words that change meaning
- [`decisions/README.md`](decisions/README.md), the form of a record
- [`../crates/map.toml`](../crates/map.toml), what each row, context and layer may import
- [`../GOVERNANCE.md`](../GOVERNANCE.md), who decides what
