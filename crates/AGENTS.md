The crates of the program: the program itself, its commands and the published language.

[`map.toml`](map.toml) lists the rows, the contexts and the layers, each with what it may import. This hub states their words, and when a part gains a hub or a rule card.

## Rules

- **A crate's folder is its place, and its package is named for that folder,** so that a path says what the code may import: [`the-map.md`](../.agents/skills/architecture/references/the-map.md). Held by MAP-002, and each import by MAP-001.
- **Code is placed by what it knows and by what it may import, before it is written,** so that none is moved afterwards: [`architecture`](../.agents/skills/architecture/SKILL.md). Held by review.
- **A hub is owed where a part owns a word or a rule of its own, and nowhere else,** so that no hub stands empty. A row gains its hub with its first such word or rule: `cli/`, `mechanisms/`, `utils/` and `wire/` have one, and `hosts/` and `http/` have none. A context gains its hub with its first crate; a crate gains one when its row holds a second crate, or when it has a rule that its row's hub lacks; and a module of a crate, or its `src/`, gains one where it owns words of its own and the crate's hub would pass its budget. Held by review.
- **A layer's rule card arrives with the first crate of that layer, and not before,** so that it has code to point at: a file of `.claude/rules/` named for the layer, whose `paths:` match that layer's folder in every context, of at most 30 lines, which points at the map, the skills and the context's page and copies none of them. Held by review.

## Map

<!-- begin generated map -->
- [`cli/`](cli/AGENTS.md): the commands, the typed client, and the programs of a pool: its runner, a turn's host and its egress.
- [`contexts/`](contexts/): the five contexts: the parts that decide, each with its own words.
- [`contexts/access/`](contexts/access/AGENTS.md): who is asking, and what they may do.
- [`contexts/board/`](contexts/board/AGENTS.md): what the work is, and what people decided about it.
- [`contexts/flow/`](contexts/flow/AGENTS.md): what happens next to a piece of work.
- [`contexts/landing/`](contexts/landing/AGENTS.md): whether a change may merge, and merging it.
- [`hosts/`](hosts/): the program: it puts the parts together, and decides nothing.
- [`hosts/firstorder/`](hosts/firstorder/): the program `firstorder`. It sets up its one logger, makes its parts once, as one value, its version, its rules, its judgements, the reader of its database, its server, the forge that `dev read` and `dev guards` ask and the server's engine reads, the machine that `up` runs on, what `serve`, `dev replay` and the commands of organisations open a database with, what `pool run` runs a pool's runner with, the transport of the card commands and their keys, and the clocks of `smoke` and `doctor`, and hands them, its words and its input to the commands, and exits with the status that they answer. In two roles it is no command, and reads none: started under one other name, it is the supervisor of an attempt on this machine; and given one word, it is a scripted turn, the program that such an attempt runs.
- [`http/`](http/): how a request over HTTP is read and its answer written, the same for every endpoint. It holds the form alone: it names no context, asks no store and judges no permission.
- [`mechanisms/`](mechanisms/AGENTS.md): closed languages and their readers, which know no word of the program.
- [`utils/`](utils/AGENTS.md): helpers that decide nothing and know no part of the program. Each crate does one thing.
- [`wire/`](wire/AGENTS.md): the published language: every shape that leaves the program.
<!-- end generated map -->

The map's other rows have no code, and so no folder.

## Language

Owns:

- **row**: a level of the workspace, which the map lists from the top down, and its folder of `crates/` once it has code. Its crates import only the rows that the map lists for it, and never one above it.
- **layer**: a level inside a context, which the map lists from `api` down to `domain`, and its folder of that context once it has code.
- **crate**: one Cargo package of the workspace, in the folder that names it.
- **host**: a crate of the row `hosts`: a program that somebody runs.
- **provider**: an outside system where a board's people are met, which the program hears and tells. Each has one crate of the row `desks`.
- **desk**: a place outside the program where a board's people are met, such as a channel of a chat tool or a team of a tracker, reached through its provider. The row `desks` is named for what its crates serve.
- **driver (of an outside system)**: a library from outside the workspace that speaks to one. Only the crates that its line of [`deny.toml`](../deny.toml) lists may name it: MAP-006. The map and `deny.toml` say driver alone for it; flow owns **driver (of the engine)**.
- **log line**: one JSON object that the program writes to its standard error through its one logger, of what the program did: read by whoever runs it, and never by a board's people. It is never a board's line of the log, which is a fact of the work, and nothing is written as both.
- **event (of a log line)**: the field of a log line that says what happened, in words joined by dots, as `engine.advance`; never board's event.
- **span**: one stretch of the program's work, such as a call outward, with fields of its own, which the program's logger writes as one log line when it closes, with how long it took, and under which the log lines written inside it stand.
- **trace (of a request)**: the spans and the log lines of one request, and of what the program does of it, joined by one id.

Reads from the specification: context, one of the five parts of the program that decide, as [`docs/spec/contexts.md`](../docs/spec/contexts.md) states it, with their order and the words that change meaning from one context to the next. Its code stands in its folder of the row `contexts`.

Never says: lane; ledger.

## Commands

```sh
cargo xtask map  # each crate and each import that the map refuses
```
