# The board's store is a port because a second store, on one file, is planned

Status: replaced by 2026-12-23-postgres-is-the-one-store-on-every-machine.md

## Context

- **What earns a port.** A port is earned by one of three reasons, and by no other: two real implementations exist, a second one is decided, or the outside world stands behind it and a test needs a stand-in for it: [`ports-as-one-value.md`](../../.agents/patterns/ports-as-one-value.md).
- **What the board has.** Its store is a port, `Store`, in [`crates/contexts/board/ports/src/store.rs`](../../crates/contexts/board/ports/src/store.rs), with one adapter, on Postgres, in [`crates/contexts/board/infrastructure`](../../crates/contexts/board/infrastructure). The port's suite, in [`crates/contexts/board/ports/src/suite.rs`](../../crates/contexts/board/ports/src/suite.rs), holds whatever store it is given to each clause, and the adapter's tests run every clause on Postgres. What only Postgres shows, its history of migrations among it, is tested in the adapter's own tests, beside the suite.
- **What the hub said.** The board's hub, [`crates/contexts/board/AGENTS.md`](../../crates/contexts/board/AGENTS.md), said that the port is earned by the second reason, a second store on another database being decided, and nothing in the tree said what that store is for.

## Decision

The board's store is a port because a second store is planned: one for an install that runs on one machine and keeps its cards in one file, by an adapter that passes the same suite as the store on Postgres. Nothing of it is built. The hub's sentence of the port points here.

## Alternatives

- **No port until the second store is built.** The use cases would call the store on Postgres directly, and the second store would first have to draw a port out of code that grew against one database, with no suite to hold it to.
- **A port earned by the third reason, a stand-in for the tests.** A store kept in memory for the tests would be a second adapter that the suite must hold, and it could not show what a unit of a real store keeps when a statement fails: [`2026-12-20-the-tests-of-an-application-may-import-its-own-infrastructure.md`](2026-12-20-the-tests-of-an-application-may-import-its-own-infrastructure.md).

## Consequences

- Each call that the port gains is one that a store on one file can answer too, with a clause of the suite that holds it; a call that only Postgres could answer would make the second store harder to write, and is weighed at review against this record.
- Until the second store is built, the suite runs on one adapter, so nothing shows that a clause is written for two. Held by review.
