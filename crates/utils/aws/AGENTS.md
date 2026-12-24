What the program asks of AWS, through its SDK, which decides nothing and knows no part of the program.

The crate `aws/`, the package `firstorder-aws`, of the row `utils`, whose [hub](../AGENTS.md) its rules join.

## Rules

- **No other crate of the workspace names the SDK's crates that reach AWS or sign for it,** so that no second way to the cloud enters unseen: each has a line of [`deny.toml`](../../../deny.toml), and one cloud stands behind ports named for what the program needs ([the record](../../../docs/decisions/2026-12-23-one-forge-and-one-cloud-behind-ports.md)). Held by MAP-006.

## Language

Owns: no word.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-aws  # the crate's tests
```
