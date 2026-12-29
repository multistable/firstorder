# Postgres is reached through sqlx, and one crate of `utils` holds its connections, their settings, the transaction and a test's database

Status: narrowed by 2026-12-23-organisations-are-native-in-shared-tables.md and by 2026-12-29-each-part-logs-in-as-its-own-database-role.md

## Context

- The board's store is a port, [`Store`](../../crates/contexts/board/ports/src/store.rs), whose unit is what another context's store writes in too, "so that what it keeps is kept or lost with the board's lines". On the day of this record, the stores of two contexts were to take part in one transaction, so both had to name one type for it; the port says which stores write in its unit.
- The port's [`Failure`](../../crates/contexts/board/ports/src/failure.rs) tells a store that is busy, and may pass, apart from one whose connection was lost, before or during `finish`. An adapter reads the database's failures into those cases.
- [`crates/map.toml`](../../crates/map.toml) lets the layer `infrastructure` import `utils/pg`, a single crate of the row `utils`, which imports nothing of the workspace.
- Which crates may name a driver, and why the crate of `utils` that the `infrastructure` crates on the database share is one of them: [`2026-12-20-a-driver-is-named-by-the-crates-that-its-line-lists.md`](2026-12-20-a-driver-is-named-by-the-crates-that-its-line-lists.md).
- On the day of this record, `cargo xtask verify` started a Postgres for the member that held the crate `firstorder-pg`, and gave its tests the server's address in `FIRSTORDER_TEST_POSTGRES_URL`; [`tools/xtask/tools.toml`](../../tools/xtask/tools.toml) pins the server's image, and [`postgres.rs`](../../tools/xtask/src/verify/postgres.rs) says which tests get a server, and how.
- Facts of the driver, from its published source outside this repository:
  - `sqlx` 0.9.1, `src/macros/mod.rs`: a query of the macro `query!` is checked against the database's schema when the program is built.
  - `sqlx-postgres` 0.9.1, `src/connection/establish.rs`: every connection is started in the time zone UTC.
  - `sqlx-postgres` 0.9.1, `src/connection/sasl.rs`: a sign-in hashes the password as many times as the server asks, 4096 by default, and its comment measures that at about 50 ms on a developer's machine.

## Decision

- **The driver is sqlx 0.9, without its default features, with `postgres` and `runtime-tokio` alone.** No macros, no migrations, no TLS, no JSON and no driver of another database enter until a change brings their first user. The macros come with the first store's queries.
- **[`crates/utils/pg`](../../crates/utils/pg/) holds what every crate that speaks to Postgres shares,** in the package `firstorder-pg`:
  - `Database`, the connections that transactions take;
  - `Timeouts`, the wait for a lock and the time that a transaction may sit idle, which the caller gives and every connection is set to, in UTC as the driver starts it;
  - `Transaction`, kept by `finish` and lost when it is dropped, the one type that the stores of contexts write in;
  - `Failure`, a closed set: busy, lost, a unique key already kept, or reported, with the server's code where it gave one;
  - `TestDatabase`, an empty database of its own for each test, on the server that `cargo xtask verify` names.
- **It re-exports no name of the driver, and hands on two of its types:** the connection that `Transaction::connection` gives, on which a store runs its queries in the transaction, and the error that `Failure::of` reads.
- **The line of sqlx in `deny.toml` lists `firstorder-pg`,** and keeps its reason.
- **The crates that hash a sign-in, `sqlx-postgres`, `sha2`, `hmac` and `digest`, are built optimised in a development build too,** in [`Cargo.toml`](../../Cargo.toml).
- **The rule that a test names nothing of the machine, TEST-002, is loosened** to admit the tests of this crate, which reach the server that `cargo xtask verify` starts through the crate's own helper, as before it admitted only a host's tests and an `infrastructure` crate's. Its home is [`tools/xtask/rules.toml`](../../tools/xtask/rules.toml).
- **Out until its first user:** listening (`LISTEN`), a pool's tuning, a role for each context, TLS and the credentials of a deployed server, the migrations' runner, connecting from an address that the host gives, and every other setting of a connection.

## Alternatives

- **Another driver, whose queries are not checked when the program is built.** Refused: a query that names a table, a column or a type that the schema lacks would fail only when it runs, in a test at best. Two kinds of driver were weighed: one whose queries are text alone, and sqlx, whose macros check them. The other ways to check a query when the program is built, a typed builder of queries and code generated from SQL, were not weighed.
- **Each `infrastructure` crate with connections of its own, and no shared crate.** Refused in [`2026-12-20-a-driver-is-named-by-the-crates-that-its-line-lists.md`](2026-12-20-a-driver-is-named-by-the-crates-that-its-line-lists.md).
- **A longer allowance of time for the tests of this crate, in place of the optimised build.** Refused: in an unoptimised build the sign-in's hashing was about half of each test's time against the tests' Postgres, and every later test of a store pays it too, so it is mended where it is made.

## Consequences

- The driver and its runtime bring 79 crates into `Cargo.lock`, each under a licence that `deny.toml` allows. The lockfile takes no release younger than 14 days on the day that it is taken, as the note of `deny.toml` on serde_json waits for one; seven were held back to the release before.
- The four crates that hash are compiled optimised in every development build, which makes their first build slower.
- The driver's types show in this crate's surface. A crate that holds a `Transaction` reaches the database through its connection, and the connection's own methods need no line of `deny.toml`: which crates import this one, and what they do through it, is held by review, as MAP-006 says. A new major release of sqlx changes this crate and its users together.
- TEST-002's sentence, and the three places that say it again, admit the tests of `utils/pg`. Its check still reads them, so they reach the server only through the crate's helper, and name nothing of the machine themselves.
- A test of a store needs the Postgres that `cargo xtask verify` starts, so a machine that runs it needs Docker; where there is none, `verify` says what to install.
- Checked queries need the schema when the program is built.
- Held by MAP-006, through the line of `deny.toml`; by the crate's tests, in [`crates/utils/pg/tests/pg/`](../../crates/utils/pg/tests/pg/main.rs); and by review, for what it hands on and what stays out.
