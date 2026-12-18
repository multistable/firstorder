# Read the hubs and load the skills before you plan or write

A skill is read only when it is asked for, and a rule that is recalled from memory is a rule that is guessed.

- **Read the hubs first:** the root [`AGENTS.md`](../../AGENTS.md), and then each `AGENTS.md` on the way down to the folder that you change. The nearest one adds to those above it.
- **Then load the skill for the work,** and open the reference that its index names:
  - [`architecture`](../../.agents/skills/architecture/SKILL.md), before a change adds a crate, a module or a file, moves code, adds a dependency, or makes one context call another;
  - [`coding-style`](../../.agents/skills/coding-style/SKILL.md), before you write or review Rust;
  - [`writing-tests`](../../.agents/skills/writing-tests/SKILL.md), before you write a test, or change code that a test holds;
  - [`writing-clis`](../../.agents/skills/writing-clis/SKILL.md), before you add or change a command, its answer or a refusal;
  - [`writing-the-specification`](../../.agents/skills/writing-the-specification/SKILL.md), before you name a type, a field or a command, or change a page of `docs/spec/`.
- **A change that adds or moves code loads the first three:** where the code goes, how it is written, and how it is tested.
- **A skill names the pattern that it rests on,** one of the three of [`.agents/patterns/`](../../.agents/patterns/decide-apart-from-apply.md).

This card points, and copies nothing: each skill's description says when it applies.
