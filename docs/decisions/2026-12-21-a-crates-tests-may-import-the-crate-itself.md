# A crate's tests may import the crate itself

Status: accepted

## Context

- **One helper, two users.** The feature `testing` of the board's store, in [`crates/contexts/board/infrastructure/src/testing.rs`](../../crates/contexts/board/infrastructure/src/testing.rs), gives the tests of the contexts above an empty database of the board's shape. The store's own tests, in [`crates/contexts/board/infrastructure/tests/infrastructure`](../../crates/contexts/board/infrastructure/tests/infrastructure), need the same database, and kept a copy of it, whose waits had come to differ from the feature's.
- **How a crate's tests get a feature of its own.** Cargo builds a crate's tests against its library with the features that the build turns on, and a crate turns one on for its own tests only by naming itself under `[dev-dependencies]` with that feature. Cargo links such a dependency under the crate's own name alone, and `cargo-deny`, which the door runs, cannot read one that the manifest gives another name: it stops on it (outside this repository: `krates` 0.22.1, `src/builder.rs`, which `cargo-deny` 0.22.3 builds its graph with). So the manifest names it by its package's name.
- **What the map said.** MAP-001 holds each import of a crate to what `crates/map.toml` lets its layer import, and [`tools/xtask/src/checks/map.rs`](../../tools/xtask/src/checks/map.rs) read a crate's import of itself as one of its layer by its layer, which no layer's list names. So it refused it.

## Decision

The map says nothing of a crate's import of itself: such an import crosses no place. The board's store names itself under `[dev-dependencies]` with the feature `testing`, and its tests take the feature's empty database.

## Alternatives

- **A copy in the store's tests.** Two copies of one helper drift, as these had.
- **The store's test target run only with the feature, by `required-features`.** A run of the crate's tests alone, with no feature, would skip them without a word.
- **The helper outside any feature.** It would be built into the store's library, which a program ships.

## Consequences

- A crate's tests may turn on any feature of the crate, and a feature that only tests turn on says so in its manifest's comment, as `testing` does.
- Held by `a_crates_tests_import_the_crate_itself`, in [`tools/xtask/tests/xtask/map/tests_may_import.rs`](../../tools/xtask/tests/xtask/map/tests_may_import.rs).
