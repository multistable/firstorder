# GitHub is the one forge and AWS the one cloud, and each stands behind ports named for what the program needs

Status: accepted

## Context

- **The forge is a port already.** Landing reads pull requests through its port `Forge`, in [`crates/contexts/landing/ports/src/forge.rs`](../../crates/contexts/landing/ports/src/forge.rs), which says what landing asks, in landing's own words. GitHub's client is named by landing's `infrastructure` alone: its line in [`deny.toml`](../../deny.toml).
- **Each driver has its own line.** A driver is named only by the crates that its line in `deny.toml` lists, and a line that lists none refuses its driver everywhere: [`2026-12-20-a-driver-is-named-by-the-crates-that-its-line-lists.md`](2026-12-20-a-driver-is-named-by-the-crates-that-its-line-lists.md). The lines for Kubernetes and for an object store list no crate yet.
- **What earns a port.** A port is earned by two real implementations, by a second one that is decided, or by a test that needs a stand-in for the world outside: [`ports-as-one-value.md`](../../.agents/patterns/ports-as-one-value.md).
- **What the program will need from a cloud:** a store for objects, tables in that store, keys that sign and seal, a workload's identity, and somewhere for turns to run.

## Decision

- **GitHub is the one forge, and AWS the one cloud, until a team asks for another.**
- **Every outside system stands behind one interface, named for what the program needs and never for the vendor.** The forge is landing's `Forge`. Objects go through one port with five calls (put, get, head, list, delete), behind which stand S3, a folder and memory. Tables go through one port that publishes them. Signing and sealing go through one port, behind which stand the cloud's key service and a key in a file. A workload's identity is checked by one verifier of any OpenID Connect issuer, by its published keys. What starts a turn is one launcher, behind which stand a Kubernetes Job and a child process.
- **An interface exists where two real implementations do, or where a test needs a stand-in.** Each of those named above is designed with its second implementation: a folder, a key in a file, a child process, and a repository on the same machine as a forge.
- **One crate names each vendor's SDK,** on its line of `deny.toml`.
- **Postgres stands behind no such interface.** It is the store, by decision ([`2026-12-23-postgres-is-the-one-store-on-every-machine.md`](2026-12-23-postgres-is-the-one-store-on-every-machine.md)), and the stores' own ports are what the tests stand in for.
- **A second forge or cloud is an adapter,** a crate behind the same port, and never a change to a context.

## Alternatives

- **Several forges and clouds now.** Refused: no team has asked, and an interface drawn for systems that nobody uses is a guess about them. Each port's second implementation, on the same machine, holds it to what the program needs.
- **The vendor's own types in the contexts.** Refused: a second forge or cloud would then be a rewrite of every context that named the first.
- **A layer that hides every cloud,** used for each call. Refused: it would be a second interface between a port and its adapter, and the ports already say what the program needs.

## Consequences

- A team on another forge or another cloud cannot use the program until an adapter for it is written. That adapter is a crate and a line of `deny.toml`, and changes no port.
- A port's calls say what the program needs, so a call that only one vendor could answer is refused at review.
- Not built yet, but for the forge's port. The change that brings each port writes its rules into the hub of the crate that holds it, and adds its driver's crate to that driver's line in `deny.toml`. Each points here.
- Held by MAP-006 through `deny.toml`, and by review.
