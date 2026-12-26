The plumbing of Postgres, which decides nothing and knows no part of the program: a database and its address, bound to no key or to one, its transactions with the order of their steps and their one time, how long a connection waits, the failures that a caller tells apart and the one reading of a failure as a store's, the run of a context's migrations under a history of its own, told the names of the roles that the caller keys, and the reading of whether a history fits them, the catalogue check of the roles that a row rule binds and of the tables that it keeps apart, and an empty database for each test, which the migrations' role owns and a role that the test names reaches.

The crate `pg/`, the package `firstorder-pg`, of the row `utils`, whose [hub](../AGENTS.md) its rules join. Why the driver is sqlx, and why one crate holds what its users share: [the record](../../../docs/decisions/2026-12-20-postgres-is-reached-through-sqlx-and-one-crate-of-utils.md).

## Rules

- **A failure of Postgres is told apart only where a port or the host names it, as the board's store's [`Failure`](../../contexts/board/ports/src/failure.rs) does, and every other is `Reported`, with the server's code where it gave one.** A case enters with its first caller and a test that holds it. Held by the tests of [`tests/pg/failure.rs`](tests/pg/failure.rs), and by review.
- **The crate re-exports no name of the driver, and hands on two of its types: the connection that `Transaction::connection` gives, on which a store runs its queries in the transaction, and the error that `Failure::of` reads,** so that a reader sees all that reaches the database past it. Which crates may name the driver: MAP-006. Held by review, as that rule says: what a crate does with the connection's own methods, which need no name of the driver, and that only `infrastructure` crates and the host, which opens the database that it hands them, import `pg/`, though the map lets the rows that import `utils` whole import it too.
- **An address asks for TLS by `verify-full` with the authority's certificate named, or for none, and any other ask is refused.** The system's roots count too, or those that the environment names in their place; a version of the driver that leaves them out is taken with a test that a certificate of another root is refused. Held by the tests of [`tests/pg/tls.rs`](tests/pg/tls.rs), but for that last.
- **The tests' server is read from `FIRSTORDER_TEST_POSTGRES_URL` in one function of the library, and no text of the crate holds its address or its password; `TestDatabase::hand_to` gives a test database's address to a program's environment alone,** so that a failed test's words give away no secret. Held by the test `a_failure_says_neither_the_address_nor_the_password`, by the program's `a_test_databases_address_reaches_the_environment_alone`, and by TEST-002, which keeps the variable out of the tests.

## Map

<!-- begin generated map -->
<!-- end generated map -->

- [`src/address.rs`](src/address.rs): `Address`. [`src/tls.rs`](src/tls.rs): whom a connection over TLS believes. [`src/database.rs`](src/database.rs): `Database`, the connections, their clock and the role they log in as. [`src/bound.rs`](src/bound.rs): `Bound`. [`src/key.rs`](src/key.rs): `Key`, and `NoKey`. [`src/timeouts.rs`](src/timeouts.rs): `Timeouts`.
- [`src/transaction.rs`](src/transaction.rs): `Transaction`, and `Isolation`. [`src/failure.rs`](src/failure.rs): `Failure`, and `Reading`.
- [`src/migrations.rs`](src/migrations.rs): `migrate`, a context's migrations run under its history, `fits`, whether a history fits them, and `Unmigrated`, why neither was done.
- [`src/catalogue.rs`](src/catalogue.rs): the catalogue check, `catalogue` and `Flaw`, `keyed` and `Gap`, `keyed_across` and `Across`.
- [`src/test_database.rs`](src/test_database.rs): `TestDatabase`, and the reading of the tests' server.

## Language

Owns:

- **address (of a database)**: the URL, of the scheme `postgres` or `postgresql`, that says which database to connect to, read once into [`Address`](src/address.rs), which is written with no user and no password; `Unread` says why a text is not read.
- **authority's certificate**: that of the authority that signs a database's server's, in PEM, in the file that an address names as its `sslrootcert`.
- **stand-in server**: a server of one test's own ([`TestServer`](src/test_server.rs)), which shows a certificate that the test made, and keeps no database.
- **test database**: an empty database of its own for one test, on the server that `FIRSTORDER_TEST_POSTGRES_URL` names, named `firstorder_test_` and 32 hexadecimal digits. Its owner, its roles and its handles are as [`TestDatabase`](src/test_database.rs) says. That server is a Postgres 17 whose user is a superuser: `cargo xtask verify` starts one where the variable is not set.
- **failure (of Postgres)**: why Postgres did not do what it was asked, a connection refused its server, or a transaction refused a step out of order or a second key, as one of the cases of [`Failure`](src/failure.rs).
- **reading (of a failure)**: a failure of Postgres, or a run of migrations that ended badly, as every store reads it (`Reading`): busy, lost, misused or corrupt, never in Postgres's words.
- **step (of a transaction)**: a rank and a key (of a step) that a caller takes in a transaction, as it takes a lock, each after the last, so that callers that lock in one order never wait on each other. The ranks are the caller's numbers; this crate knows none of them.
- **history (of migrations)**: the table in which a database keeps which of one context's migrations it has run, one for each context and named by it from its first migration on, so that each context numbers its migrations from 1. How two runs take turns, and what a run leaves of a newer release's migrations: [`migrate`](src/migrations.rs). A table kept beside the log asks more, since a program that does not keep it writes lines and no rows: the release before keeps it already, or the release that adds it fills it from the log. A history *fits* a context's migrations where each ran as it is now, later ones beside them or not; it is *behind* them where some have not run; the database is *unkept* where it keeps no such history, behind each of them; it is *unfit* where one ran and has since changed, or failed partway (`Unfit`).
- **told (role)**: a role's name that a run of migrations is told under its caller's key, as the setting `firstorder.` and the key, for its transaction alone; a migration grants to it with `format('%I', …)` and makes no role. A crate declares their keys as `told` under `[package.metadata.migrations]`, which the check [`queries`](../../../tools/xtask/src/checks/queries.rs) reads.
- **database role**: a role of Postgres that a store or a run of migrations logs in as, one of three: the **migrations'**, which owns the tables, so that no row rule binds it; the **callers'**, under which a request for one key runs; and the **platform's**, under which a program's own work runs, and which may read across keys. A run is told the last two ([`DatabaseRoles`](src/migrations.rs)). What each may do is its caller's to say.
- **catalogue check**: Postgres's catalogue, read for what lets a role pass a row rule by (`catalogue`, each a `Flaw`), and for what lets a row of one key reach a transaction of another through the database's own objects (`keyed`, each a `Gap`). A context whose tables carry the row rule runs both in its store's tests.
- **read across keys**: a role's read, bound to none, of every key's rows of tables that a caller names (`Across`), by a policy for `SELECT` and that role alone whose expression is that none is bound; `keyed_across` passes it and nothing wider, in tables of `smallint`, `integer`, `bigint`, `uuid`, `date`, `timestamp`, `timestamptz` or a domain over one.
- **key (of a database)**: what a bound database's transactions each set first, for themselves alone, and what a row rule compares a table's rows with: a lower-case letter, then lower-case letters, digits and hyphens, 63 characters at most, since this crate splices it into the statement that sets it (`Key`). A transaction says the key that it set, or none (`Transaction::key`).
- **bound (database)**: a database bound to one key when it is made, which gives transactions alone, each of which sets the key as its first statement, in the setting that `Bound::SETTING` names (`Bound`). A `Database` is bound to none: its transactions set no key until one binds itself, once, at one call site (`Transaction::bind_to`).
- **row rule**: Postgres's rule on a table's rows, which here compares a row's key (of a database), its column that a migration names, with the setting of a bound transaction, enabled and not forced; whom it binds, and which rows each role reaches: [`Bound`](src/bound.rs). Never *rule* alone, which is the tools' and the commands'.
- **time (of a transaction)**: its one time, read from the server's clock at the first ask and the same at every later one, in microseconds since the Unix epoch; or the time that a test fixed on its database's handle, by `Database::fixed`.

Reads from Postgres: database, schema and search path, connection, transaction, lock, role, setting (a session's or a transaction's named value, as `SET` gives it), superuser, isolation and read only (a transaction's, which its methods set), timeout (the two that `Timeouts` sets), a failure's code, and, as the catalogue check reads them, policy (of a table: what lets its rows through, permissive or restrictive, as `CREATE POLICY` makes it; never board's policy), view and materialized view, domain (of a type, as `CREATE DOMAIN` makes it), function, unique index, exclusion constraint, foreign key, foreign table, rewrite rule (as `CREATE RULE` makes it) and trigger (of a table), in Postgres's own sense; this row needs no owner for them. Reads from the driver, sqlx: migration, one of a context's files of SQL, numbered, that a history runs once, in the driver's own sense.

Never says: lane; ledger.

## Commands

```sh
cargo xtask verify --member crates  # the crate's tests, against the Postgres that `verify` starts
```
