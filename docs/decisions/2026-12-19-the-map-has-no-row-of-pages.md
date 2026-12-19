# The map has no row of pages, and a person's front end is a client of the published language

Status: accepted

## Context

[`crates/map.toml`](../../crates/map.toml) listed a row `pages`, between `connectors` and `cli`, which said "The web pages: a person's way to the same commands." and could import `cli`, `mechanisms`, `wire` and `utils`. No crate stood in it. `firstorder describe` listed it among its rows ([`crates/wire/src/row.rs`](../../crates/wire/src/row.rs)), and the schema of that answer published it as a known value of the set `Row` ([`contracts/describe.json`](../../contracts/describe.json)).

The maintainer, who approves the project's public contracts ([`GOVERNANCE.md`](../../GOVERNANCE.md)), decided that no crate of the workspace draws the screens that a person uses. The project is to have one front end, in a folder of its own at the top, `ui/`, which reaches the program as any client does.

A published shape only grows ([`crates/wire/AGENTS.md`](../../crates/wire/AGENTS.md)), and OUT-003 refuses a known value that a change takes away. The change that takes the row out also moves the schemas from `schemas/` to `contracts/`, so OUT-003, which compares each schema with the same path on `main`, compared nothing in it. So the loss was put to the check by hand: on a branch of `main`, with `pages` taken out of `schemas/describe.json` alone, `cargo xtask schemas` exited 1 and said:

```text
[OUT-003] schemas/describe.json:1: A program that reads the older shape cannot read this one: the shape, `Row` no longer knows the value `pages`. — fix: Keep what was published, and add beside it: a new field as optional, or a new type under another name where the field must be required.
```

## Decision

- The map has no row `pages`, and the row `hosts` no longer names it. No crate draws a person's screens; a front end is a client outside `crates/` that reaches the program in the published language alone, as any client does. The rule's home is [`placing.md`](../../.agents/skills/architecture/references/placing.md).
- `describe` no longer lists the row, since the rows that the program answers are the map's.
- `pages` stays a known value of the published set `Row`, as the check's fix asks: its sentence says that no crate stands in the row any longer, and that it is kept because it was published. `Row::ALL`, the rows that `describe` answers, leaves it out.
- A **sign-in**, in the context access, is a person signed in to the program, where it said the web pages: [`docs/spec/access.md`](../spec/access.md), and its row in section 4 of [`docs/spec/contexts.md`](../spec/contexts.md). It follows from this decision; the word and its sense, a person signed in where another might say session, are the same.

## Alternatives

- **Keep the row, with no crate in it.** Refused: the map would list a place that no code is to take, and `describe` would tell every client of it.
- **Take `pages` out of the published set as well.** Refused: a published shape only grows, and OUT-003 refuses the loss, as above. Kept, the value costs one case of the enum and one line of the schema.

## Consequences

- `describe` answers seven rows. The test `the_answer_and_the_map_agree` holds them to the map, and holds the schema's set `Row` to them and to `pages`, the one value that it keeps because it was published.
- MAP-002 refuses a crate in `crates/pages/`, a folder that the map no longer gives. That no crate draws a person's screens, and that a front end reaches the program in the published language alone, is held by review.
- The change that adds the front end adds its folder to the root hub, as every folder at the top is.
