A Postgres server on a person's own machine, which decides nothing and knows no part of the program.

The crate `postgres-server/`, the package `firstorder-postgres-server`, of the row `utils`, whose [hub](../AGENTS.md) its rules join. It is no client of Postgres: that is [`pg/`](../pg/AGENTS.md).

## Language

Owns: no word.

Reads from Postgres: server, in Postgres's own sense.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-postgres-server  # the crate's tests
```
