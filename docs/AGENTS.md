The public prose: what firstorder promises, decides and stands for.

A member that holds Markdown alone. No code depends on it; the code and the hubs, each folder's `AGENTS.md`, take a context's words from it.

## Rules

- **A word enters in the `## Language` of the part that uses it, in that part's sense, before the code says it; each context keeps its own sense of a shared word,** and the code and the other guides that use it follow in the same change: [`a-word.md`](../.agents/skills/writing-the-specification/references/a-word.md). Held by review.
- **A `## Language` has up to four parts, in this order:** Owns, Reads from, Translates at and Never says. A hub leaves out a part that has nothing to say; a context's page keeps the part, and says so in it. A context's words have one home, its page: a hub reads them from it, with a link, and never restates a definition. Held by review.
- **A page states a law only with the test that holds it,** named in the same change, so that no page promises what nothing checks. Held by review.
- **[`spec/contexts.md`](spec/contexts.md) says what [`crates/map.toml`](../crates/map.toml) says of the contexts and their order.** Where the two differ the map holds, since MAP-001 holds every crate to it, and the page is mended. That the two agree is held by review.
- **The contexts, their order and the table of the words that change meaning are changed only in a pull request of their own,** which the maintainer approves, so that no change of code moves a word in passing. Held by review.
- **A page cites only what is in this repository,** so that every citation resolves; a record cites as [`decisions/README.md`](decisions/README.md) says. Held by review.
- **A decision that a reader will ask "why" about gets a record,** in the form that [`decisions/README.md`](decisions/README.md) gives, so that the reason is written once, as of its day, and no reader has to ask. Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`charter.md`](charter.md): what firstorder is for, its ten principles, what it is not and what it commits to.
- [`spec/contexts.md`](spec/contexts.md): the five contexts, their order, and the words whose meaning changes from one to the next.
- [`spec/flow.md`](spec/flow.md), [`spec/landing.md`](spec/landing.md), [`spec/board.md`](spec/board.md) and [`spec/access.md`](spec/access.md): a page for each of the four contexts of the work, with its words.
- [`decisions/`](decisions/README.md): the records of decisions, each named for the day it was proposed and for what it decides.
- [`security/`](security/threat-model.md): the threat model, the security architecture and who secures what, each saying what is designed and what is built.

## Language

Owns:

- **specification**: the pages of `spec/`, which state in public words what the program is and does.
- **page**: one file of `spec/`, on one context or on one area.
- **statement**: one numbered item of a page, on one matter, most often one sentence, or one row of its tables.
- **law**: a statement of a context's page that code keeps and a named test holds.
- **record**: one file of `decisions/`, which says why a decision was made.

Never says: lane and ledger, which no part of the program says; a name, a path or a title that is not in this repository, but for what a record may cite as [`decisions/README.md`](decisions/README.md) says.

## Commands

```sh
cargo test --package firstorder-wire the_answer_and_the_map_agree  # the program's own list of contexts against crates/map.toml, which spec/contexts.md restates
```

## Pointers

- [`spec/contexts.md`](spec/contexts.md), the page of the contexts: the five, their order and the words that change meaning
- [`decisions/README.md`](decisions/README.md), the form of a record
- [`../crates/map.toml`](../crates/map.toml), what each row, context and layer may import
- [`../GOVERNANCE.md`](../GOVERNANCE.md), who decides what
