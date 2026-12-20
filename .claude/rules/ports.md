---
paths:
  - "crates/contexts/*/ports/**"
---
# The layer `ports`

The traits of a context that the layers above call and an `infrastructure` implements, with the values that cross them: what a store or an outside system is asked, and what it answers.

- **What it may import, and what it reaches:** its line of [`crates/map.toml`](../../crates/map.toml). It names no driver and no outside system: a port says what is asked in the context's words, as [`ports-as-one-value.md`](../../.agents/patterns/ports-as-one-value.md) says.
- **Where a piece of it goes:** [`architecture`](../../.agents/skills/architecture/SKILL.md).
- **How it is typed, and how it refuses:** [`coding-style`](../../.agents/skills/coding-style/SKILL.md). **How it is tested:** [`writing-tests`](../../.agents/skills/writing-tests/SKILL.md).
- **Its words and its laws:** its context's page under [`docs/spec/`](../../docs/spec/contexts.md), and the context's hub beside the crate.

This rule card points: the file or the rule that a line names is the home of what the line says, and holds where the two differ.
