# The tests of an application may import the infrastructure of their own context

Status: accepted

## Context

- **What the map says of the two layers.** In [`crates/map.toml`](../../crates/map.toml), an `application` holds the use cases, which talk to ports, and it may import `ports`, `domain`, `mechanisms` and `wire`. It may not import `infrastructure`, so no use case can name an adapter.
- **What the check reads.** MAP-001 reads every dependency that a manifest names by a path, for the crate's tests as for its code: [`the-map.md`](../../.agents/skills/architecture/references/the-map.md). So a test of an `application` could import no adapter either.
- **What a use case promises.** The board's store is a port that writes in one unit of the store at a time: [`crates/contexts/board/ports/src/store.rs`](../../crates/contexts/board/ports/src/store.rs). What a use case does with that unit, and what is kept when a write fails inside it, shows only against a store that keeps units.
- **What existed.** On the day of this record, no context had an `application`: the board's was to be the first, and to arrive with the first adapter of that port. [`crates/contexts/`](../../crates/contexts/) shows which contexts have one.

## Decision

A layer of the map may name, in `tests_may_import`, layers of its own context that its tests alone may import besides. The map names one: the tests of an `application` may import `infrastructure`. The rule's home is the comment above the layers in [`crates/map.toml`](../../crates/map.toml), which MAP-001 holds every crate to, and [`the-map.md`](../../.agents/skills/architecture/references/the-map.md) says it for a person.

- The import stands under `[dev-dependencies]`, which cargo gives to more than a crate's tests, as that comment says. A crate that a manifest names for its code as well is an import of the code, and is refused as before.
- It reaches the crate's own context alone. Of another context, a test imports what the code may: that context's `application`.
- No other layer gains a list. A `domain` stays pure for its tests as for its code.

## Alternatives

- **A second store, kept in memory, for the tests.** It is a second adapter of every port, which the port's own suite would have to hold as well, and it cannot show what a unit of a real store does when a statement fails.
- **The use cases' tests in `infrastructure`.** That crate would import `application`, which stands above it, for its tests; the same exception, turned upward.
- **The use cases' tests in the host.** The host puts the parts together. Its tests would be the only ones of each use case, behind the whole program and far from the code that they hold.
- **A crate of tests for each context.** A new place in the map for each context, for what one line says.
- **`application` lists `infrastructure` for its code.** A use case could then name an adapter, and the port would no longer be what it talks to.

## Consequences

- A test of an `application` that imports its adapter needs whatever that adapter speaks to, so it is slower than a test of a `domain`. A rule that the port's stand-in shows is still tested with the stand-in.
- How such a test gets what its adapter speaks to is the adapter's to offer: the test names no environment and no network (TEST-002), and its layer may import no crate of `utils`. That arrives with the first such test.
- The library and the program of an `application` still name no adapter: MAP-001 refuses the import outside `[dev-dependencies]`, and its finding says that the tests alone may.
- Held by MAP-001, in [`tools/xtask/src/checks/map.rs`](../../tools/xtask/src/checks/map.rs), and by the tests of [`tools/xtask/tests/xtask/map/tests_may_import.rs`](../../tools/xtask/tests/xtask/map/tests_may_import.rs).
