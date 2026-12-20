---
paths:
  - "crates/contexts/*/domain/**"
---
# The layer `domain`

The pure core of a context: what a command writes, or why it is refused, and how the log folds into the state that the next decision reads.

- **What it may import, and what it reaches:** its line of [`crates/map.toml`](../../crates/map.toml). It reaches no clock, network, file or random source: the time, the policy and every other fact come in as values, as [`ports-as-one-value.md`](../../.agents/patterns/ports-as-one-value.md) says, and a decision is kept apart from acting on it, as [`decide-apart-from-apply.md`](../../.agents/patterns/decide-apart-from-apply.md) says.
- **Where a piece of it goes:** [`architecture`](../../.agents/skills/architecture/SKILL.md).
- **How it is typed, and how it refuses:** [`coding-style`](../../.agents/skills/coding-style/SKILL.md). **How it is tested:** [`writing-tests`](../../.agents/skills/writing-tests/SKILL.md).
- **Its words and its laws:** its context's page under [`docs/spec/`](../../docs/spec/contexts.md), and the context's hub beside the crate.

This rule card points: the file or the rule that a line names is the home of what the line says, and holds where the two differ.
