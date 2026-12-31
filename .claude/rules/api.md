---
paths:
  - "crates/contexts/*/api/**"
---
# The layer `api`

What callers come in by: a transport adapted to a context's use cases, which decides no rule of the context. It reads what a request shows, hands it to the application, and answers.

- **What it may import, and what it reaches:** its line of [`crates/map.toml`](../../crates/map.toml).
- **How it reads a request, in which order, and writes an answer:** the crate [`http`](../../crates/http/src/lib.rs), which does so alike for every endpoint; what is the context's own comes in its place in that order.
- **Its paths, headers and limits:** `wire::endpoints`, which the context's page names, so that a client reads the same values.
- **Where a piece of it goes:** [`architecture`](../../.agents/skills/architecture/SKILL.md).
- **How it is typed, and how it refuses:** [`coding-style`](../../.agents/skills/coding-style/SKILL.md). **How it is tested:** [`writing-tests`](../../.agents/skills/writing-tests/SKILL.md).
- **Its words and its laws:** its context's page under [`docs/spec/`](../../docs/spec/contexts.md), and the context's hub beside the crate.

This rule card points: the file or the rule that a line names is the home of what the line says, and holds where the two differ.
