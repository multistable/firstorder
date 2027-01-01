The commands, the typed client, and the programs of a pool: its runner, a turn's host and its egress.

The row `cli`: `cli/`, the commands (`firstorder-cli`), `client/`, the typed client (`firstorder-client`), `runner/`, the runner of a pool (`firstorder-runner`), and `turn/`, the scripted turn (`firstorder-turn`), each with a hub of its own, which states the words that it owns and reads, and whose rules join these.

## Rules

- **Load the skill [`writing-clis`](../../.agents/skills/writing-clis/SKILL.md) before you add or change a command, its answer or a refusal,** so that a command is written from its rules as written: the skill is the long form of every rule here. Held by review.
- **What a command answers is a type of [`wire/`](../wire/AGENTS.md), and this row adds no shape and no code of a refusal,** so that every caller reads one language. Held by review.

## Map

<!-- begin generated map -->
- [`cli/`](cli/AGENTS.md): the commands. Each line of words is answered with one line of JSON, the envelope of the published language, last, after any sayings, and with the status to exit with.
- [`client/`](client/AGENTS.md): the typed client of the server: each call carried once, and its answer read as the envelope of the published language, whatever its status, but a page of the feed, which is lines, each one object of JSON, and the server's readiness.
- [`runner/`](runner/AGENTS.md): the runner of a pool: it claims attempts, starts each that it can where its pool runs turns, and hands back what it cannot run.
- [`turn/`](turn/AGENTS.md): the scripted turn: a script that the program carries plays a turn in its host's place, reports it and ends it, and no agent runs.
<!-- end generated map -->

## Language

Owns: no word.

Never says: lane; ledger.

## Pointers

- [`writing-clis`](../../.agents/skills/writing-clis/SKILL.md), how a command is written, and each rule with what holds it
- [`../wire/AGENTS.md`](../wire/AGENTS.md), the envelope, the refusal and its codes
