# The door writes each crate's descriptions of its queries again, against its migrations, and refuses those that differ

Status: accepted

## Context

- A crate builds each query of `sqlx`'s macros against the description of it that its folder's `.sqlx/` stores, and never against a database: [`.cargo/config.toml`](../../.cargo/config.toml) sets `SQLX_OFFLINE`. The board's store holds such queries, and its hub says how they are written again: [`crates/contexts/board/AGENTS.md`](../../crates/contexts/board/AGENTS.md).
- A description is found by a hash of its query's text (`sqlx-macros-core` 0.9.1, `src/query/mod.rs` and `data.rs`), so a query whose text changes, and has no description, stops the build. A migration that changes what a query reads does not: the description still holds the column's type and whether it may be null as they were, and the crate builds against them.
- The same files show how the descriptions are written: where `SQLX_OFFLINE` is false and `DATABASE_URL` names a database, the macros describe each query against it, and write the description into the folder that `SQLX_OFFLINE_DIR` names. A crate that is built already writes none, since nothing that they read is tracked but the migrations.
- `cargo sqlx prepare --check` is sqlx's command for this. It comes with `sqlx-cli`, which sqlx releases on crates.io alone, as source, with no built program: the repository's tags have no release of their own. It describes against a database that is already migrated, and a description that no query has it lets pass, with a warning (`sqlx-cli` 0.9.1, `src/prepare.rs`, outside this repository).
- `cargo xtask verify` starts a throwaway Postgres of the pinned image for the tests of the member that holds the crates, or takes the one that `FIRSTORDER_TEST_POSTGRES_URL` names: [`postgres.rs`](../../tools/xtask/src/verify/postgres.rs).

## Decision

- **A check of the member `crates`, `queries`, holds each crate's descriptions to what the macros write now:** [`tools/xtask/src/checks/queries.rs`](../../tools/xtask/src/checks/queries.rs). For each crate of the workspace whose folder holds `.sqlx/`, it makes a database of its own on the tests' server, runs in it the crate's migrations, those of its folder `migrations/`, in the order of their versions, builds the crate again with each of its targets and the macros describing against that database into a folder of the run's own, removes the database, and compares the two folders, file by file and byte for byte.
- **A description that differs, one that no query has, and one that a query lacks are each a finding,** at its file; a build that fails against the migrated database is a failed tool, in cargo's words.
- **Postgres's own `psql` makes the database and runs the migrations:** inside the server's container, by its socket, where `verify` started the server and names the container in `FIRSTORDER_TEST_POSTGRES_CONTAINER`; and else from the `PATH`, by the server's address, with the password in its variables.
- **It is a check of `kind = "test"`,** since it needs the tests' server: `--fast` leaves it out.

## Alternatives

- **`cargo sqlx prepare --check`, as `sqlx-cli` gives it.** Refused: the tool would be built from source on every machine and in CI, outside what `tools.toml` pins by a hash; it would still need the database migrated first; and it lets a description that no query has pass.
- **The migrations run by a program of the workspace through sqlx,** an example of `firstorder-pg`. Refused: that crate reads the tests' server in one function of its library, and names no address in any other text; and the door would still need the database's address to build against.
- **A test in each crate that holds queries.** Refused: the macros describe a query as the crate is built, before any test runs, and a crate that forgot the test would be checked by nothing.
- **A hash of the migrations, stored beside the descriptions.** Refused: it is a copy that a person keeps true by hand, and it sees neither a description that no query has nor one written against another schema.

## Consequences

- A run of the whole door builds the crates that hold queries once more, and their tests again after, since the check cleans them first.
- A server that the caller gives needs a `psql` on the `PATH`.
- What the check does not see, `cargo xtask explain queries` says.
- Held by the tests of [`tools/xtask/tests/xtask/verify/queries.rs`](../../tools/xtask/tests/xtask/verify/queries.rs): a stale description, one left and one lacking are each refused, at its place, and one written alike is not; the migrations run by their versions, and the one that undoes another never; the database is removed after a build that failed.
