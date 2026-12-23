---
paths:
  - "crates/contexts/*/processes/**"
---
# The layer `processes`

Long coordination that keeps state: a loop over its context's use cases, as one value, which waits on an event that it is handed and tells its caller what a person reads.

- **What it may import, and what it reaches:** its line of [`crates/map.toml`](../../crates/map.toml). The clock, the wait and every store come in as values, as [`ports-as-one-value.md`](../../.agents/patterns/ports-as-one-value.md) says.
- **Where a piece of it goes:** [`architecture`](../../.agents/skills/architecture/SKILL.md).
- **How it is typed, and how it refuses:** [`coding-style`](../../.agents/skills/coding-style/SKILL.md). **How it is tested:** [`writing-tests`](../../.agents/skills/writing-tests/SKILL.md).
- **Its words and its laws:** its context's page under [`docs/spec/`](../../docs/spec/contexts.md), and the context's hub beside the crate.

This rule card points: the file or the rule that a line names is the home of what the line says, and holds where the two differ.
