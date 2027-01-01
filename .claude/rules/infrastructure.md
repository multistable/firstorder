---
paths:
  - "crates/contexts/*/infrastructure/**"
---
# The layer `infrastructure`

The adapters of a context: each meets a port of the context for one outside system, and translates without deciding.

- **What it may import, and what it reaches:** its line of [`crates/map.toml`](../../crates/map.toml). It names an outside system's driver only where [`deny.toml`](../../deny.toml) lists the crate on the driver's line, asks an outside system over HTTP through [`crates/utils/outward`](../../crates/utils/outward/AGENTS.md), which bounds the call and opens its span, and reaches Postgres through [`crates/utils/pg`](../../crates/utils/pg/AGENTS.md), whose transaction is the unit that two contexts' stores share.
- **Where a piece of it goes:** [`architecture`](../../.agents/skills/architecture/SKILL.md).
- **How it is typed, and how it refuses:** [`coding-style`](../../.agents/skills/coding-style/SKILL.md). **How it is tested:** [`writing-tests`](../../.agents/skills/writing-tests/SKILL.md), and its port's suite, which every adapter of the port passes, as [`ports-as-one-value.md`](../../.agents/patterns/ports-as-one-value.md) says; a new context's tests hand that suite their stores in the one shape of flow's [`Stores`](../../crates/contexts/flow/ports/src/suite/stores.rs).
- **Its queries and its migrations:** the hub of its context says how a query's description is written again.
- **Its words and its laws:** its context's page under [`docs/spec/`](../../docs/spec/contexts.md), and the context's hub beside the crate.

This rule card points: the file or the rule that a line names is the home of what the line says, and holds where the two differ.
