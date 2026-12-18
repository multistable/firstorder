# Read the hubs and load the skills before you plan or write

A skill is read only when it is asked for, and a rule recalled from memory is a rule guessed.

- **Read the hubs first:** the root [`AGENTS.md`](../../AGENTS.md), then each one down to the folder that you change.
- **Then load the skill for the work,** and the reference that its index names:
  - [`architecture`](../../.agents/skills/architecture/SKILL.md), before a change adds or moves code, adds a dependency, or makes one context call another;
  - [`coding-style`](../../.agents/skills/coding-style/SKILL.md), before you write or review Rust;
  - [`writing-tests`](../../.agents/skills/writing-tests/SKILL.md), before you write or change a test;
  - [`writing-clis`](../../.agents/skills/writing-clis/SKILL.md), before you add or change a command;
  - [`writing-the-specification`](../../.agents/skills/writing-the-specification/SKILL.md), before you name a type, a field or a command, or change a page of `docs/spec/`;
  - [`guides`](../../.agents/skills/guides/SKILL.md), before you write or change a hub, a skill or a rule card;
  - [`shipping`](../../.agents/skills/shipping/SKILL.md), when a change is done;
  - [`triaging-review`](../../.agents/skills/triaging-review/SKILL.md), when a change is to be read.
- **A change that adds or moves code loads the first three.**
- **Where a skill rests on a pattern, its index links it.** The three patterns are in [`.agents/patterns/`](../../.agents/patterns/decide-apart-from-apply.md).

This rule card points: each skill's own description says when it applies, and holds where the two differ.
