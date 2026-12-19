# The map has no row of pages, and a person's front end is a client of the published language

Status: accepted

## Context

[`crates/map.toml`](../../crates/map.toml) listed a row `pages`, between `connectors` and `cli`, which said "The web pages: a person's way to the same commands." and could import `cli`, `mechanisms`, `wire` and `utils`. No crate stood in it. `firstorder describe` listed it among its rows ([`crates/wire/src/map/row.rs`](../../crates/wire/src/map/row.rs)), and the schema of that answer published it as a known value of the set `Row` ([`contracts/describe.json`](../../contracts/describe.json)).

The maintainer, who approves the project's public contracts ([`GOVERNANCE.md`](../../GOVERNANCE.md)), decided that no crate of the workspace draws the screens that a person uses. The project is to have one front end, in a folder of its own at the top, which reaches the program as any client does.

A published shape only grows ([`crates/wire/AGENTS.md`](../../crates/wire/AGENTS.md)), and OUT-003 refuses a known value that a change takes away. The change that takes the row out also moves the schemas to `contracts/`, so OUT-003, which compares each schema with the same path on `main`, compared nothing in it. So the loss was put to the check by hand: on a branch of `main`, with `pages` taken out of the schema at its old path alone, `cargo xtask schemas` exited 1 with one finding of OUT-003. It said that a program that reads the older shape cannot read the new one, since `Row` no longer knows the value `pages`, and that the fix is to keep what was published and add beside it.

## Decision

- The map has no row `pages`, and the row `hosts` no longer names it. No crate draws a person's screens; a front end is a client outside `crates/` that reaches the program in the published language alone, as any client does. The rule's home is [`placing.md`](../../.agents/skills/architecture/references/placing.md).
- `describe` no longer lists the row, since the rows that the program answers are the map's.
- `pages` stays a known value of the published set `Row`, as the check's fix asks: its sentence says that no crate stands in the row any longer, and that it is kept because it was published. `Row::ALL`, the rows that `describe` answers, leaves it out.

## Alternatives

- **Keep the row, with no crate in it.** Refused: the map would list a place that no code is to take, and `describe` would tell every client of it.
- **Take `pages` out of the published set as well.** Refused: a published shape only grows, and OUT-003 refuses the loss, as above. Kept, the value costs one case of the enum and one line of the schema.

## Consequences

- `describe` answers seven rows. The test `the_answer_and_the_map_agree` holds them to the map, and holds the schema's set `Row` to them and to `pages`, the one value that its list `KEPT` names. That a row which the map drops stays a known value is held by OUT-003.
- MAP-002 refuses a crate in a folder of a row that the map no longer lists. That no crate draws a person's screens, and that a front end reaches the program in the published language alone, is held by review.
- The change that adds the front end's folder changes the root hub too, as that hub asks of a change that adds a folder at the top.
