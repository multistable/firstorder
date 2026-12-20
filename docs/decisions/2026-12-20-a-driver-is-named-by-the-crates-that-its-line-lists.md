# A driver is named only by the crates that its line lists: its infrastructure crates, and the one crate of utils that they share

Status: accepted

## Context

- **What the rule said.** Until this record, MAP-006 in [`tools/xtask/rules.toml`](../../tools/xtask/rules.toml) said that a driver enters by one door: the one crate that `wrappers` names on its line of [`deny.toml`](../../deny.toml). It asked the two reads to hold that this crate is an `infrastructure`. No crate names a driver yet, so every line in `deny.toml` refuses its driver everywhere.
- **What the map allows.** In [`crates/map.toml`](../../crates/map.toml), a layer `infrastructure` may import `utils/pg`: the crate of the row `utils` that is to hold what every `infrastructure` on the database shares, such as its connections and a transaction. The same file lets the rows `hosts`, `connectors`, `cli` and `mechanisms` import the row `utils` whole.
- **What a driver's query macros expand to.** This repository does not show it yet, since no crate names the driver. The driver's own source shows it, outside this repository: in `sqlx-macros-core` 0.9.1, the code that `query!` expands to (`src/query/args.rs`, `output.rs` and `mod.rs`) names paths from `::sqlx`. Such a path is looked up among the calling crate's own dependencies, so a crate that uses the macros must depend on the driver itself, under its name; a re-export from another crate is not where those paths look. The same driver's documentation of `query!` (`sqlx` 0.9.1, `src/macros/mod.rs`) calls it a statically checked query, checked against the database's schema when the program is built. The change that adds the first crate to use the macros shows both in this repository.

So the first crate to name the database's driver is one of `utils`, and the first `infrastructure` after it names the same driver directly. With one crate per driver, the rule would refuse both.

## Decision

- A driver is named only by the crates that `wrappers` lists on its line of `deny.toml`. The rule's home is MAP-006 in [`tools/xtask/rules.toml`](../../tools/xtask/rules.toml), and [`the-map.md`](../../.agents/skills/architecture/references/the-map.md) says it for a person.
- A line lists crates of two kinds alone: each `infrastructure` that speaks to that driver's system, and the one crate of `utils` that those share.
- A crate is added to its driver's line in the change that adds the crate.

## Alternatives

- **One crate that wraps the driver, which every query passes through.** Refused. A query that passes through a wrapper's functions as a string is not checked when the program is built, so a query that no longer fits the schema fails only when it runs.
- **A re-export of the macros through the shared crate.** Refused. The paths of their expansion name the driver from the root of the calling crate, and a re-export does not change where they look, as above.
- **No shared crate: each `infrastructure` with connections of its own.** Refused, though this repository does not show the case yet. The specification names a unit of the store, one transaction all of whose writes are kept or lost together ([`docs/spec/board.md`](../spec/board.md)), for the board alone. The case shows when a unit is written by two contexts' `infrastructure` crates: with connections of their own, they would have no one type for the transaction that both take part in.

## Consequences

- A driver's line may grow, by one crate for each `infrastructure` that speaks to its system.
- MAP-006, in the check `dependencies`, refuses a crate that names a driver whose line does not list it. That each listed crate is one of the two kinds is held by review alone: by the two reads that a change to `deny.toml`, a held path, waits for.
- A crate of `utils` that names a driver can be imported by every row that may import `utils` whole. Which crates import it is held by review.
