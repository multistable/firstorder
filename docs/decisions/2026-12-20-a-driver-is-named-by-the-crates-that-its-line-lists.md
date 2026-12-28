# A driver is named only by the crates that its line lists, and its line's reason says which

Status: accepted

## Context

- **What the rule said.** Until this record, MAP-006 in [`tools/xtask/rules.toml`](../../tools/xtask/rules.toml) said that a driver enters by one door: the one crate that `wrappers` names on its line of [`deny.toml`](../../deny.toml). It asked the two reads to hold that this crate is an `infrastructure`. When this record was written, no crate named a driver, so every line in `deny.toml` refused its driver everywhere; that file says which crates each line lists.
- **What the map allowed.** On the day of this record, the map let a layer `infrastructure` import `utils/pg`, and stated the import alone. That crate of `utils` was to hold what every `infrastructure` on the database shares, such as its connections and a transaction. The map of that day let the rows `hosts`, `connectors`, `cli` and `mechanisms` import the row `utils` whole. When this record was written, it said of the layer `infrastructure`, and `firstorder describe` published, "The only way in for a driver or an outside system.", which a crate of `utils` that names a driver would make untrue. [`crates/map.toml`](../../crates/map.toml) says what each row and each layer is, and what it may import.
- **What a driver's query macros expand to.** When this record was written, this repository did not show it, since no crate named the driver. The driver's own source shows it, outside this repository: in `sqlx-macros-core` 0.9.1, the code that `query!` expands to (`src/query/args.rs`, `output.rs` and `mod.rs`) names paths from `::sqlx`. Such a path is looked up among the calling crate's own dependencies, by their names. So a crate that uses the macros needs a dependency under the driver's name that holds the driver's paths. It need not be the driver: a crate that re-exports the driver whole, taken under the driver's name, serves. The same driver's documentation of `query!` (`sqlx` 0.9.1, `src/macros/mod.rs`) calls it a statically checked query, checked against the database's schema when the program is built. The change that added the first crate to use the macros was to show both in this repository: [`the-map.md`](../../.agents/skills/architecture/references/the-map.md) says which dependency a crate that uses a driver's macros needs, and [the board's hub](../../crates/contexts/board/AGENTS.md) what each query of its store is built against.

So the first crate to name the database's driver is one of `utils`, and the first `infrastructure` after it names the same driver directly. With one crate per driver, the rule would refuse both.

## Decision

- A driver is named only by the crates that `wrappers` lists on its line of `deny.toml`. The rule's home is MAP-006 in [`tools/xtask/rules.toml`](../../tools/xtask/rules.toml), and [`the-map.md`](../../.agents/skills/architecture/references/the-map.md) says it for a person.
- Each line's reason says which crates may name its driver. The database's says its `infrastructure` crates and the one crate of `utils` that they share; the other lines keep theirs. That each listed crate is one that its line's reason allows is held by the two reads.
- A crate is added to its driver's line in the change that adds the crate.

## Alternatives

- **One crate that holds the connections and every context's queries,** as the rule's earlier words implied. Refused. An `infrastructure` is a layer of one context ([`crates/map.toml`](../../crates/map.toml)), and no context reads another's tables ([`docs/spec/contexts.md`](../spec/contexts.md)). As a crate of `utils`, it would know every context, where the map says that a crate of `utils` knows no part of the program.
- **One crate that wraps the driver, which every query passes through as a string.** Refused. Such a query is not checked when the program is built, so a query that no longer fits the schema fails only when it runs.
- **The shared crate taken under the driver's name.** The shared crate re-exports the driver whole, and every `infrastructure` takes it under the driver's name, so the macros' paths resolve and one crate alone names the driver. Refused, for two reasons. First, every crate that takes the shared crate then holds the whole driver with no line that lists it, so the list that the two reads hold gives way to whatever the map lets import a crate of `utils`. Second, a dependency that bears another crate's name misleads whoever reads the manifest.
- **A plain re-export of the macros through the shared crate.** Refused. The paths of their expansion look for a dependency under the driver's name in the calling crate, and a re-export under another name does not change where they look, as above.
- **No shared crate: each `infrastructure` with connections of its own.** Refused. The board's port names a unit that two contexts take part in: its type, `Store::Unit` in [`crates/contexts/board/ports/src/store.rs`](../../crates/contexts/board/ports/src/store.rs), is one that another context's store which names the same unit writes in, so that what it keeps is kept or lost with the board's lines. With connections of their own, two contexts' `infrastructure` crates would have no one type for that transaction.

## Consequences

- A driver's line may grow, by one crate for each `infrastructure` that speaks to its system.
- MAP-006, in the check `dependencies`, refuses a crate that names a driver whose line does not list it. That each listed crate is one that its line's reason allows is held by review alone: by the two reads that a change to `deny.toml`, a held path, waits for.
- A crate of `utils` that names a driver can be imported by every row that may import `utils` whole. Which crates import it is held by review.
- The map's sentence for the layer `infrastructure` is mended in a change to the map of its own, which the maintainer approves, as [`placing.md`](../../.agents/skills/architecture/references/placing.md) asks of a change to the map.
