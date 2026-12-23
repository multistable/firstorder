# Postgres is the one store, on one machine as in a deployment, and no second store is built

Status: accepted

## Context

This replaces [`2026-12-21-a-store-on-one-file.md`](2026-12-21-a-store-on-one-file.md), which planned a second store for an install on one machine, one that keeps its cards in one file. That record decided what earns the board's store its port, and the hubs of access and flow gave the same reason for theirs. Under [`ports-as-one-value.md`](../../.agents/patterns/ports-as-one-value.md) a port is earned by one of three reasons, and anything else is called directly; but the map keeps `application` from importing `infrastructure` ([`crates/map.toml`](../../crates/map.toml)), so a use case cannot call a database directly.

- **One unit, three contexts.** The stores of access and flow write in a unit of the board's store, so that what they keep is kept or lost with the board's lines: [`crates/contexts/access/ports/src/store.rs`](../../crates/contexts/access/ports/src/store.rs) and [`crates/contexts/flow/ports/src/store.rs`](../../crates/contexts/flow/ports/src/store.rs). Each states its place in the order of locks that the board's store gives.
- **What only Postgres shows is already tested on it.** The board's store has one adapter, on Postgres. The port's suite holds it to each clause. Its own tests hold what only Postgres shows, among it the history of migrations that [`crates/utils/pg/src/migrations.rs`](../../crates/utils/pg/src/migrations.rs) runs.
- **The door already runs a real server.** `cargo xtask verify` starts a Postgres for the tests: [`tools/xtask/src/verify/postgres.rs`](../../tools/xtask/src/verify/postgres.rs). [`tools/xtask/tools.toml`](../../tools/xtask/tools.toml) pins its image at major version 16.
- **Text sorts by its collation.** A collation that the operating system provides can sort the same text in another order on another platform. Postgres 17 added a built-in collation provider that does not depend on the platform, with the locale `C.UTF-8` (PostgreSQL 17, `doc/src/sgml/release-17.sgml`, outside this repository).
- **A durable-execution engine is allowed for and not used.** [`deny.toml`](../../deny.toml) holds a line for one such engine's SDK, and no crate names it. Flow's engine runs its beats over the trait `Engine`, in [`crates/contexts/flow/application/src/engine.rs`](../../crates/contexts/flow/application/src/engine.rs). It keeps its lease and its due times in the same database as the log.

## Decision

- **Postgres is the program's one store, on every machine.** No store on one file is built, and no store on another database.
- **Postgres 17 or later, with one collation that sorts alike on every platform,** on a laptop as in a deployment: the built-in `C.UTF-8`, or plain `C` on both where a deployment's managed server does not take the first when a database is created. Both sort alike, and which one it is is settled when a managed server is tried. A release pins one major version.
- **The command that runs the whole program on one machine starts Postgres as a child process.** It fetches Postgres once, checks it against a digest that the program carries, and keeps its data in a folder of the user's own. It uses a container only where Postgres cannot run that way. It takes the address of an existing server where one is given. It refuses a data folder of another major version, and names the step that moves the data.
- **A context's store keeps its port, because the map earns it.** With one store, a use case still reaches the database through its store's trait, since `application` may not import `infrastructure`. The pattern's three reasons stand, and decide every other port.
- **The board's store meets the third reason as well:** Postgres stands behind it, and the tests of its callers stand on a store that twists one of its calls. That store is `Twisted`, in [`crates/contexts/board/ports/src/suite/stores/twisted.rs`](../../crates/contexts/board/ports/src/suite/stores/twisted.rs), and it brings about a failure that a database gives only at a moment that no test chooses.
- **The engine keeps its state in Postgres alone.** A durable-execution engine waits until a team asks for one, and the trait `Engine` remains the seam that it would stand behind.

## Alternatives

- **A second store on one file,** as the record of 21 December planned. Refused. A second dialect would write again the unit that three contexts share, the order of locks and the migrations, and the rules that keep one organisation's rows from another's, as [`2026-12-23-organisations-are-native-in-shared-tables.md`](2026-12-23-organisations-are-native-in-shared-tables.md) decides them. Every clause of the suite would then have to hold for two stores. A team that moved from a laptop to a deployment would also change stores, and with them what it had tested.
- **Postgres in a container on every machine.** Refused as the first way in. A first run would need a container runtime that nothing else needs. The container stays as the way in where Postgres cannot run as a child process.
- **Whatever Postgres the machine has.** Refused. Text would sort by the platform's collation, and a data folder written by one major version would be read by another.
- **A store kept in memory for the tests.** Refused already in [`2026-12-20-the-tests-of-an-application-may-import-its-own-infrastructure.md`](2026-12-20-the-tests-of-an-application-may-import-its-own-infrastructure.md).
- **A durable-execution engine under flow's engine now.** Refused. It is a second system to run, and a second store of the engine's state, before any team needs what it adds. The lease and the due times in Postgres do what the engine does today.

## Consequences

- The first run on a machine fetches a build of Postgres that is linked against the machine's C library. A machine with no such build, or a user that is root, takes the container or an address.
- The suite still runs on one adapter. A clause that only Postgres could answer is no longer weighed against a second store.
- The line in `deny.toml` for the durable-execution engine's SDK stays, and refuses it everywhere.
- Not built yet: the command for one machine, the fetch, and the move of the pinned server from 16 to 17. The change that brings the command writes its rules into the hub of the command line, [`crates/cli/cli/AGENTS.md`](../../crates/cli/cli/AGENTS.md). The change that moves the pin writes the collation into the hub of [`crates/utils/`](../../crates/utils/AGENTS.md). Each points here.
- Held by the port's suite and the adapter's tests; by review, for a second store or a second engine proposed again.
