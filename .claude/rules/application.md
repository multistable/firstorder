---
paths:
  - "crates/contexts/*/application/**"
---
# The layer `application`

The use cases of a context: each applies what the domain decides, on the ports that it is handed, and the layer alone is what a context above reaches of the context.

- **What it may import, and what it reaches:** its line of [`crates/map.toml`](../../crates/map.toml). Each store and each outside system comes in as the value of a port, as [`ports-as-one-value.md`](../../.agents/patterns/ports-as-one-value.md) says, and the decision is the domain's, as [`decide-apart-from-apply.md`](../../.agents/patterns/decide-apart-from-apply.md) says. Where it asks a lower context, it asks as rule 3 of [`docs/spec/contexts.md`](../../docs/spec/contexts.md) says: through that one's `application` alone, or through that of a context between them.
- **What it hands up:** what its root, `lib.rs`, publishes, and nothing else of the context: [`across-contexts.md`](../../.agents/skills/architecture/references/across-contexts.md).
- **Where a piece of it goes:** [`architecture`](../../.agents/skills/architecture/SKILL.md).
- **How it is typed, and how it refuses:** [`coding-style`](../../.agents/skills/coding-style/SKILL.md). **How it is tested:** [`writing-tests`](../../.agents/skills/writing-tests/SKILL.md), against its own `infrastructure` where its line's `tests_may_import` lets it.
- **Its words and its laws:** its context's page under [`docs/spec/`](../../docs/spec/contexts.md), and the context's hub beside the crate.

This rule card points: the file or the rule that a line names is the home of what the line says, and holds where the two differ.
