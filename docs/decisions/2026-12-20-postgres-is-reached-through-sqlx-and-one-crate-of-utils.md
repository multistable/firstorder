# Postgres is reached through sqlx, and one crate of `utils` holds its connections, their settings, the transaction and a test's database

Status: accepted

## Context

- The board's store is a port, [`Store`](../../crates/contexts/board/ports/src/store.rs), whose unit is what another context's store writes in too, "so that what it keeps is kept or lost with the board's lines". The stores of two contexts take part in one transaction, so both name one type for it.
- The port's [`Failure`](../../crates/contexts/board/ports/src/failure.rs) tells a store that is busy, and may pass, apart from one whose connection was lost, before or during `finish`. An adapter reads the database's failures into those cases.
- [`crates/map.toml`](../../crates/map.toml) lets the layer `infrastructure` import `utils/pg`, and no other layer, and the row `utils` imports nothing of the workspace.
- [`deny.toml`](../../deny.toml) refused every database's driver in every crate, since no crate that names one was built.
- `cargo xtask verify` starts a Postgres 16, of the image that [`tools/xtask/tools.toml`](../../tools/xtask/tools.toml) pins, for the member that holds the crate `firstorder-pg`, and gives its tests the server's address in `FIRSTORDER_TEST_POSTGRES_URL`: [`postgres.rs`](../../tools/xtask/src/verify/postgres.rs).

## Decision

- **The driver is sqlx 0.9, without its default features, with `postgres` and `runtime-tokio` alone.** No macros, no migrations, no TLS, no JSON and no driver of another database enter until a change brings their first user. The macros, which check each query against the schema when the program is built, come with the first store's queries.
- **[`crates/utils/pg`](../../crates/utils/pg/) holds what every crate that speaks to Postgres shares,** in the package `firstorder-pg`:
  - `Database`, the connections that transactions take;
  - `Timeouts`, the wait for a lock and the time that a transaction may sit idle, which the caller gives and every connection is set to, in UTC as the driver sets it;
  - `Transaction`, kept by `finish` and lost when it is dropped, the one type that the stores of contexts write in;
  - `Failure`, a closed set: busy, lost, a unique key already kept, or reported, with the server's code where it gave one;
  - `TestDatabase`, an empty database of its own for each test, on the server that `cargo xtask verify` names.
- **The line of sqlx in `deny.toml` names `firstorder-pg` among its wrappers.**
- **Out until its first user:** listening (`LISTEN`), a pool's tuning, a role for each context, TLS and the credentials of a deployed server, the migrations' runner, connecting from an address that the host gives, and every other setting of a connection.

## Alternatives

- **A driver whose queries are not checked when the program is built.** Refused: a query that names a table, a column or a type that the schema lacks would fail only when it runs, in a test at best.
- **Each `infrastructure` crate with connections of its own, and no shared crate.** Refused: it leaves no one type for a transaction that two of them take part in, which the board's unit asks for, and each would repeat the settings, the reading of failures and a test's database.

## Consequences

- The driver and its runtime bring 79 crates into `Cargo.lock`, each under a licence that `deny.toml` allows. The lockfile takes no release younger than 14 days, as the note of `deny.toml` on serde_json waits for one; six were held back to the release before.
- The driver's types show in this crate's surface: a transaction's connection is sqlx's, and a failure is read from sqlx's error. So an `infrastructure` crate that runs a query names sqlx too, and a new major release of sqlx changes this crate and its users together.
- A test of a store needs the Postgres that `cargo xtask verify` starts, so a machine that runs it needs Docker; where there is none, `verify` says what to install.
- Checked queries need the schema when the program is built: the change that brings them says how.
- Held by MAP-006, which lets the driver in only by the crates that its line names; by MAP-001 and the map, which let only `infrastructure` import this crate; by the crate's tests, in [`crates/utils/pg/tests/pg/`](../../crates/utils/pg/tests/pg/main.rs); and by review, for what stays out.
