A store of objects, each by its key, which decides nothing and knows no part of the program.

The crate `objects/`, the package `firstorder-objects`, of the row `utils`, whose [hub](../AGENTS.md) its rules join. It holds nothing yet: the store's calls, its adapters and the suite that each adapter passes come with their first code.

## Language

Owns:

- **object (of a store)**: the bytes that a store keeps under one key, written whole and read whole. Another sense than a configured object of the published language, which a store of objects never names.
- **key (of an object)**: the name under which a store keeps one object: segments of text, joined by `/`. Another sense than the key (of a database) that [`pg/`](../AGENTS.md) owns.

Never says: lane; ledger; port, which is a context's layer.

## Commands

```sh
cargo test --package firstorder-objects  # the crate's tests
```
