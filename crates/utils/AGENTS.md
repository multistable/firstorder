Helpers that decide nothing and know no part of the program. Each crate does one thing.

The row `utils`, which holds one crate today: `pg/`, the plumbing of Postgres, in the package `firstorder-pg`. This hub speaks for that crate too. Why the driver is sqlx, and why one crate holds what its users share: [the record](../../docs/decisions/2026-12-20-postgres-is-reached-through-sqlx-and-one-crate-of-utils.md).

## Rules

- **A failure of Postgres is told apart only where a port names it, as the board's store's [`Failure`](../contexts/board/ports/src/failure.rs) does, and every other is `Reported`, with the server's code where it gave one,** so that no case stands without a caller to act on it. A case enters with its first caller and a test that holds it. Held by the tests of [`pg/tests/pg/failure.rs`](pg/tests/pg/failure.rs), and by review.
- **`pg/` re-exports no name of the driver, and hands on two of its types: the connection that `Transaction::connection` gives, on which a store runs its queries in the transaction, and the error that `Failure::of` reads,** so that a reader sees all that reaches the database past it. Which crates may name the driver: MAP-006. Held by review, as that rule says: what a crate does with the connection's own methods, such as COPY, which need no name of the driver, and that only `infrastructure` crates and the host, which opens the database that it hands them, import `pg/`, though the map lets the rows that import `utils` whole import it too.
- **The tests' server is read from `FIRSTORDER_TEST_POSTGRES_URL` in one function of the library, and no text of the crate holds its address or its password; `TestDatabase::hand_to` gives a test database's address to a program's environment alone,** so that a failed test's words give away no secret. Held by the test `a_failure_says_neither_the_address_nor_the_password`, by the program's `a_test_databases_address_reaches_the_environment_alone`, and by TEST-002, which keeps the variable out of the tests.

## Map

<!-- begin generated map -->
- [`pg/`](pg/): the plumbing of Postgres, which decides nothing and knows no part of the program: a database and its address, its transactions with the order of their steps and their one time, how long a connection waits, the failures that a caller tells apart and the one reading of a failure as a store's, the run of a context's migrations under a history of its own and the reading of whether a history fits them, and an empty database for each test, which the migrations' role owns and a role that the test names reaches.
<!-- end generated map -->
- [`pg/src/address.rs`](pg/src/address.rs): `Address`, a database's address, read once. [`pg/src/database.rs`](pg/src/database.rs): `Database`, the connections and their clock. [`pg/src/timeouts.rs`](pg/src/timeouts.rs): `Timeouts`, how long a role's connections wait for a lock and let a transaction sit idle.
- [`pg/src/transaction.rs`](pg/src/transaction.rs): `Transaction`. [`pg/src/failure.rs`](pg/src/failure.rs): `Failure`, `Reading`.
- [`pg/src/migrations.rs`](pg/src/migrations.rs): `migrate`, a context's migrations run under its history; `fits`, whether a history fits them, read and never written, which answers a `Fit`; and `Unmigrated`, why they did not run, or why whether they fit could not be read.
- [`pg/src/test_database.rs`](pg/src/test_database.rs): `TestDatabase`, an empty database for each test, which the migrations' role owns, and which hands it out as a role that the test names, holds a history's lock, keeps a test's own statements, lists its tables and finds the session that waits for a lock where a test asks; and the reading of the tests' server.

## Language

Owns:

- **address (of a database)**: the URL, of the scheme `postgres` or `postgresql`, that says which database to connect to, read once into `Address`, which is written as its host and its database's name alone, or its host alone where it names none; `Unread` says why a text is not read: it is none, as one whose user slipped out of place, or whose host, socket's folder or database's name, as the driver takes each from it or from Postgres's own variables, holds what it may not; or TLS is asked for, by its `sslmode` or the environment's `PGSSLMODE`, which this build does not speak, and `Unread::fix` says where to stop asking.
- **test database**: an empty database of its own for one test, on the server that `FIRSTORDER_TEST_POSTGRES_URL` names, named `firstorder_test_` and 32 hexadecimal digits, which the migrations' role owns, with every table in it, and which a role that the test names reaches (`as_role`); who that role stands for is the caller's to say. `as_role` makes a role that the server does not hold as one that owns nothing and is a member of no role, and takes one that it holds as it is. The server holds each role once, made at its first use, for every test database, and never drops it. In each test database, each role waits for a lock and lets a transaction sit idle as its own settings there say. A test takes the migrations' handle where it names no role, and the tests' superuser's for a fault that it plants; `remove` drops the database; `NotMade` says why one was not made. That server, for the tests of `pg/` and of each store, is a Postgres 17 whose user is a superuser: `cargo xtask verify` starts one in Docker where the variable is not set.
- **failure (of Postgres)**: why Postgres did not do what it was asked, or why a transaction refused a step out of order, as one of the five cases that [`failure.rs`](pg/src/failure.rs) states: busy, lost, unique, out of order and reported. Each store has failures of its own, which its adapter reads from these through `Reading`.
- **reading (of a failure)**: a failure of Postgres as a store reads it, one of the four cases that [`failure.rs`](pg/src/failure.rs) states: busy, lost, misused and corrupt, the last with a sentence that gives its case and its code and never what Postgres said. A store that tells a race on a unique key apart reads that key first.
- **step (of a transaction)**: a rank and a key that a caller takes in a transaction, as it takes a lock, each after the last, so that callers that lock in one order never wait on each other. The ranks are the caller's numbers; this crate knows none of them.
- **history (of migrations)**: the table in which a database keeps which of one context's migrations it has run, one for each context and named by it from its first migration on, so that each context numbers its migrations from 1. Two runs of one history take turns, by a lock of the transaction's that the history names. A history may hold later migrations than a program's, which a newer release ran: the program's run leaves them, so that a release rolled back still starts, and each migration leaves the schema readable by the release before it. A table kept beside the log asks more, since a program that does not keep it writes lines and no rows: the release before keeps it already, or the release that adds it fills it from the log. A history *fits* a context's migrations where each ran as it is now, later ones beside them or not; it is *behind* them where some have not run; the database is *unkept* where it keeps no such history, behind each of them; it is *unfit* where one ran and has since changed, or failed partway.
- **time (of a transaction)**: its one time, read from the server's clock at the first ask and the same at every later one, in microseconds since the Unix epoch; or the time that a test fixed on its database's handle, by `Database::fixed`.

Reads from Postgres: database, connection, transaction, lock, role, superuser, timeout (the wait for a lock, and the time that a transaction may sit idle, both of which `Timeouts` sets), and a failure's code, in Postgres's own sense; this row needs no owner for them. Reads from the driver, sqlx: migration, one of a context's files of SQL, numbered, that a history runs once, in the driver's own sense.

Never says: lane; ledger.

## Commands

```sh
cargo xtask verify --member crates  # the crate's tests, against the Postgres that `verify` starts
```
