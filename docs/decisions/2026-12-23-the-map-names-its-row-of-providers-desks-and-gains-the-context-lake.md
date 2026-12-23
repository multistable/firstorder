# The map names its row of providers `desks`, gains the context `lake`, and lists ahead of their code the crates that its layers will import

Status: accepted

## Context

- **What the map listed.** [`crates/map.toml`](../../crates/map.toml) had a row `connectors`, "One outside place each, joined to the published language.", which could import `mechanisms`, `wire` and `utils` and no crate of its own row. No crate stood in it. Four contexts stood in one order, flow, landing, board and access, and the layer `infrastructure` could import `ports`, `domain`, `wire` and the one crate `utils/pg`.
- **What is published.** `firstorder describe` answers the map's rows and contexts ([`crates/wire/src/map/row.rs`](../../crates/wire/src/map/row.rs), [`context.rs`](../../crates/wire/src/map/context.rs)), and its schema publishes each as a known value of the sets `Row` and `Context`, with its sentence ([`contracts/describe.json`](../../contracts/describe.json)). The test `the_answer_and_the_map_agree` holds the two lists to the map. OUT-003 refuses a change that takes a known value away, and compares no sentence. The row `pages` left the map the same way, and stayed a known value: [`2026-12-19-the-map-has-no-row-of-pages.md`](2026-12-19-the-map-has-no-row-of-pages.md).
- **What the map allows ahead of the code.** Its first comment says that a name is listed before it has code. The check `map` reads a single crate in a layer's list by its row alone, and asks nothing of a row's folder, so a name with no crate passes: [`tools/xtask/src/checks/map.rs`](../../tools/xtask/src/checks/map.rs). A change to the map lands in a pull request of its own, ahead of the code ([`the-map.md`](../../.agents/skills/architecture/references/the-map.md)).
- **What the work ahead needs.** A crate for each outside system where a board's people are met, which shares code of its row: a place repaired the same way for each, and the writes queued for each of them. An analytical store of the work, which keeps the files of the work and the tables published from them, and reads what it keeps as any client does. A store of files that an `infrastructure` names beside the database; a sender of webhooks, which the board's `infrastructure` sends through; and the operating system's sandbox, in which landing's adapters run a repository's own commands on a person's machine.

## Decision

- **The row `connectors` is `desks`**, "The providers, a crate each, and the code that they share. A provider is an outside system where a board's people are met, which the program hears and tells." It may import `desks`, `mechanisms`, `wire` and `utils`: its crates share code of their own row, which the row names itself to allow, as `cli` does. It imports no context. The row `hosts` names `desks` where it named `connectors`. **provider** and **desk** are stated in the hub of [`crates/`](../../crates/AGENTS.md).
- **`connectors` stays a known value of the published set `Row`,** as `pages` does: its sentence says that no crate stands in the row any longer, and that it is kept because it was published. `Row::ALL`, the rows that `describe` answers, leaves it out, and `desks` takes its place there.
- **The context `lake` stands at the top of the contexts, with `may_import = []`,** "The analytical store of the work: its files, and the tables published from them." It reaches no context, and none reaches it, since none lists it. Its grade is core. [`docs/spec/contexts.md`](../spec/contexts.md) states its place: the four contexts of the work keep their order, and lake stands above them, apart.
- **The layer `infrastructure` may import `mechanisms/webhooks`, `utils/objects` and `utils/sandbox`** beside `utils/pg`, each a single crate by its path, ahead of its code.
- **Nothing else of the map changes.** A crate of a row that the row's list already allows enters with its code, and no line: the row `cli` already lets one of its crates import another, and the rows `mechanisms` and `utils` hold a crate in a folder of its own.

## Alternatives

- **Keep the name `connectors`.** Refused: the row is named for what its crates serve, the desks where a board's people are met, as the hub of [`crates/`](../../crates/AGENTS.md) states; a row named for another word would be a second name for it.
- **Take `connectors` out of the published set.** Refused: a published shape only grows, and OUT-003 refuses the loss. Kept, the value costs one case of the enum and one line of the schema.
- **The row `desks` imports no crate of its own row.** Refused: each provider would then hold its own copy of the code that every provider shares, kept in step by hand. The cost is that one provider may import another; review holds that none does.
- **The lake below the other contexts, or among them.** Refused: the order says which contexts a context may use. At the bottom, every context could list the lake; among them, those above it could. At the top it may name none, and its empty list says that it names none.
- **The lake reads the other contexts' stores.** Refused: it would hold their tables' shapes, and every change of a store would be a change of the lake. It reads what it keeps as any client does, in the published language.
- **Each line of the map with the first crate that needs it.** Refused: each would be a pull request of its own, ahead of its code, for the same approval; listed at once, a crate whose place the map already gives arrives without coming back to the map.
- **A line for a crate that signs with a cloud's keys.** Refused: no layer imports it. The host joins it to the database's login and hands a context the implementation of its signing port.

## Consequences

- `describe` answers seven rows and five contexts. Its schema knows `desks` and `lake` beside every value that it knew; a reader of the older schema keeps a value that it does not know as it came and decides nothing on it, as the set's own description says.
- A crate of `crates/connectors/` stands at no place of the map: MAP-002.
- A crate of `desks` that imports a context, a lake that reaches another context, and a context that reaches the lake are each refused by MAP-001, as the cases of [`tools/xtask/tests/xtask/map.rs`](../../tools/xtask/tests/xtask/map.rs) plant them. That one provider imports no other is held by review.
- A line of the map names a crate that may never be written. The check cannot tell, so the change that would take such a line out is review's, as is a line that the map holds for a crate that is gone.
- The drivers of the crates named here, the store of files and the cloud's SDK among them, get their lines of [`deny.toml`](../../deny.toml) with the first crate that names each: MAP-006.
