The plumbing of Postgres: a database and its address, bound to no key or to one, its transactions with the order of their steps, the rows that they hold and their one time, how long a connection waits, the failures that a caller tells apart and the one reading of a failure as a store's, the run of a context's migrations under a history of its own, told the names of the roles that the caller keys, and the reading of whether a history fits them, the catalogue check of the roles that a row rule binds and of the tables that it keeps apart, the reading of what keeps a database's role from serving, and an empty database for each test, taken as the database role that the test names.

The crate `pg/`, the package `firstorder-pg`, of the row `utils`, whose [hub](../AGENTS.md) its rules join. Why sqlx and one crate: [the record](../../../docs/decisions/2026-12-20-postgres-is-reached-through-sqlx-and-one-crate-of-utils.md).

## Rules

- **A failure of Postgres is told apart only where a port or the host names it, as the board's store's [`Failure`](../../contexts/board/ports/src/failure.rs) does, and every other is `Reported`, with the server's code where it gave one.** A case enters with its first caller and a test that holds it. Held by [`tests/pg/failure.rs`](tests/pg/failure.rs), and by review.
- **The crate re-exports no name of the driver, and hands on two of its types: the connection that `Transaction::connection` gives, on which a store runs its queries, and the error that `Failure::of` reads,** so that a reader sees all that reaches the database past it. Which crates may name the driver: MAP-006. Held by review, as that rule says: what a crate does with the connection's own methods, which need no name of the driver, and that only `infrastructure` crates and the host, which opens their database, import `pg/`, though the map lets each row that imports `utils` whole do so.
- **Each transaction is one span, whose field `org` is the key that it is bound to, all that this crate knows of whose work it is,** so that a slow or failed one is found by its organisation; it holds no statement and no user's name. At `debug` an idle engine writes about 35,000 a day, 4 a beat, and a beat with 50 cards due 200 to 450. Held by [`tests/pg/transaction/span.rs`](tests/pg/transaction/span.rs); what opens none: `cargo xtask explain LOG-007`.
- **An address asks for TLS by `verify-full` with the authority's certificate named, or for none, and any other ask is refused.** Why: [the record](../../../docs/decisions/2026-12-26-a-database-is-reached-over-tls-only-where-its-server-is-checked.md). The system's roots count too, or the environment's instead; a driver that leaves them out is taken with a test that another root's certificate is refused. Held by [`tests/pg/tls.rs`](tests/pg/tls.rs), but for that last. The driver presents a client's certificate that `PGSSLCERT` or `sslcert` names: nothing refuses it, and no test holds that.
- **A password that is asked again goes only to a server that is checked, and nothing writes it; one that ended reads as lost, not corrupt, and is one log line.** Held by its [tests](tests/pg/tls/password.rs) and [failure's](tests/pg/failure/refused.rs).
- **The tests' server is read from `FIRSTORDER_TEST_POSTGRES_URL` in one function of the library, and no text of the crate holds its address or its password; `TestDatabase::hand_to` gives a test database's address to a program's environment alone,** so that a failed test's words give away no secret. Held by the test `a_failure_says_neither_the_address_nor_the_password`, by the program's `a_test_databases_address_reaches_the_environment_alone`, and by TEST-002, which keeps the variable out of the tests.

## Map

<!-- begin generated map -->
<!-- end generated map -->

- [`src/address.rs`](src/address.rs): `Address`. [`src/tls.rs`](src/tls.rs): whom a connection over TLS believes. [`src/database.rs`](src/database.rs): `Database`, the connections, their clock and their login. [`src/database/password.rs`](src/database/password.rs): their password, asked again. [`src/bound.rs`](src/bound.rs): `Bound`. [`src/key.rs`](src/key.rs): `Key`. [`src/timeouts.rs`](src/timeouts.rs): `Timeouts`.
- [`src/transaction.rs`](src/transaction.rs): `Transaction`. [`src/transaction/span.rs`](src/transaction/span.rs): its span. [`src/failure.rs`](src/failure.rs): `Failure`, and `Reading`.
- [`src/migrations.rs`](src/migrations.rs): `migrate`, `fits` and `Unmigrated`, of a context's migrations; `made_roles`.
- [`src/catalogue.rs`](src/catalogue.rs): the catalogue check. [`src/unready.rs`](src/unready.rs): `unready`.
- [`src/test_database.rs`](src/test_database.rs): `TestDatabase`, and the reading of the tests' server. [`src/store_database.rs`](src/store_database.rs): `StoreDatabase`, and `DatabaseRole`. [`src/test_server.rs`](src/test_server.rs): `TestServer`.

## Language

Owns:

- **address (of a database)**: the URL, of the scheme `postgres` or `postgresql`, of a database, read once into `Address`, which is written with no user and no password; `Unread` says why a text is not read, or another user refused.
- **authority's certificate**: that of the authority that signs a server's, in PEM, in the file that an address's `sslrootcert` names.
- **source (of a password)**: what gives a database its password, asked as it opens and every five minutes after (`PasswordSource`).
- **stand-in server**: a test's own server (`TestServer`), which shows a certificate that the test made, and keeps no database.
- **test database**: an empty database for one test (`TestDatabase`), on the server that `FIRSTORDER_TEST_POSTGRES_URL` names, a Postgres 17, its user a superuser; `cargo xtask verify` starts one where none is named.
- **failure (of Postgres)**: why Postgres, a connection or a transaction did not do as asked (`Failure`).
- **reading (of a failure)**: a failure of Postgres, or a run of migrations that ended badly, as every store reads it (`Reading`): busy, lost, misused or corrupt, never in Postgres's words.
- **step (of a transaction)**: a rank and a key (of a step) that a caller takes in a transaction, like a lock, each after the last, so that callers that lock in one order never wait on each other.
- **held (row)**: a row that a caller noted in a transaction as locked by one of its steps (`Transaction::hold`, `holds`).
- **history (of migrations)**: the table in which a database keeps which of one context's migrations it has run, each context's own, so that each numbers its own from 1. How runs take turns, and what one leaves of a newer release's migrations: `migrate`. What a table kept beside the log asks more: [the record](../../../docs/decisions/2026-12-21-a-history-of-migrations-may-hold-later-ones.md). A history *fits* a context's migrations, is *behind* them or is *unfit*, and a database that keeps none is *unkept*: `Fit` and `Unfit`.
- **told (role)**: a role's name that a run of migrations is told under its caller's key (`migrate`). A crate declares the keys as `told` under `[package.metadata.migrations]`, for the check [`queries`](../../../tools/xtask/src/checks/queries.rs).
- **database role**: a role of Postgres that a store or a run of migrations logs in as, one of three: the **migrations'**, which owns the tables, so that no row rule binds it; the **callers'**, under which a request for one key runs; and the **platform's**, under which a program's own work runs, and which may read across keys. A run is told the last two (`DatabaseRoles`).
- **catalogue check**: Postgres's catalogue, read for what lets a role pass a row rule by (`catalogue`, each a `Flaw`), and for what of the database's own objects lets a row of one key reach another's transaction (`keyed`, each a `Gap`). A context whose tables carry the row rule runs both in its store's tests.
- **unready (database)**: one that may not be served from under a row rule: its connections run as another role than their *login*, the role that they log in as, or as one that passes a row rule by, or open with the key set or a timeout off (`Unready`).
- **read across keys**: a role's read, bound to none, of every key's rows of tables that a caller names (`Across`), by a policy for `SELECT` and that role alone that holds where none is bound; `keyed_across` passes it and nothing wider, in tables of types that it lists.
- **key (of a database)**: what each transaction of a bound database sets first, for itself alone, and a row rule compares a table's rows with, in the form of `Key`.
- **bound (database)**: a database bound to one key when it is made, whose transactions each set it first, in the setting `Bound::SETTING`. A `Database` is bound to none: its transactions set no key until one binds itself, once, at one call site (`Transaction::bind_to`).
- **row rule**: Postgres's rule on a table's rows, which here compares a row's key (of a database), its column that a migration names, with a bound transaction's setting, enabled and not forced; whom it binds, and which rows each role reaches: `Bound`. Never *rule* alone, which is the tools' and the commands'.
- **time (of a transaction)**: its one time, the server's or a test's (`Transaction::time`).
- **outcome (of a transaction)**: how it ended, as its span says: `kept`, `dropped`, `failed` or `unknown`, each as `Transaction` says.

Reads from Postgres: database, schema and search path, connection, transaction, lock, role, setting (a session's or a transaction's value, as `SET` gives it), superuser, isolation and read only (a transaction's, which its methods set), timeout, a failure's code, and, as the catalogue check reads them, policy (of a table, `CREATE POLICY`'s; never board's), view and materialized view, domain (`CREATE DOMAIN`'s), function, operator, operator class, collation, unique index, exclusion constraint, foreign key, foreign table, rewrite rule (`CREATE RULE`'s), trigger and default, in Postgres's own sense. Reads from the driver, sqlx: migration, one of a context's files of SQL, numbered, that a history runs once.

Never says: lane; ledger.

## Commands

```sh
cargo xtask verify --member crates  # the crate's tests, against the Postgres that `verify` starts
```
