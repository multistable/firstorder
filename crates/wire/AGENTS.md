The published language: every shape that leaves the program.

The row `wire`, which is this one crate, the package `firstorder-wire`, with the schemas that other languages read the shapes by.

## Rules

- **The types here are the source, and each file of [`contracts/`](../../contracts/describe.json) is written from them by `cargo xtask gen`, never by hand,** so that no other language reads what the code does not say. Held by the check `gen`, and by the test `the_committed_schema_is_what_the_type_says`.
- **A published shape only grows:** no field and no known value is taken away or retyped, and no field of a published type is newly required, so that an older reader still reads a newer answer and an older writer still writes one. Held by OUT-003; [`a-change.md`](../../.agents/skills/writing-the-specification/references/a-change.md#a-published-shape) says how a shape changes.
- **A set that may grow is an enum here and any text in its schema,** so that the code matches it in full and a reader takes a value that a newer program wrote: [`types.md`](../../.agents/skills/coding-style/references/types.md#a-set-that-may-grow-says-so). Held by the test `the_schema_admits_what_a_newer_program_may_say`, among the tests of the program, in `crates/hosts/`.
- **This crate imports nothing of the workspace,** so that whatever speaks the language needs nothing else of the program. Held by MAP-001.
- **The rows, the contexts and the layers that the program answers are the map's, with the map's sentences,** so that the program never answers a part that the map lacks. Held by the test `the_answer_and_the_map_agree`, which also holds the schema's known values to the answer's and to those that its list `KEPT` names. A row that the map drops stays a known value, since a published shape only grows: held by OUT-003.
- **A shape's name and each of its fields enter `## Language` below before the code says them,** so that a word has one definition. Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/envelope.rs`](src/envelope.rs), [`src/refusal.rs`](src/refusal.rs), [`src/next.rs`](src/next.rs) and [`src/description.rs`](src/description.rs): the shapes of an answer.
- [`src/cases.rs`](src/cases.rs): what `dev cases` answers.
- [`src/row.rs`](src/row.rs), [`src/context.rs`](src/context.rs) and [`src/layer.rs`](src/layer.rs): the rows, the contexts and the layers, as the program names them.
- [`src/open.rs`](src/open.rs): how a set that may grow is published.
- [`src/generated.rs`](src/generated.rs): the files that are written from the types, which [`examples/schemas.rs`](examples/schemas.rs) writes.

## Language

Owns:

- **published language**: the shapes that leave the program, each stated by a type of this crate and by the schema that the type writes. A **shape** is one of them.
- **contract**: what the project publishes and keeps; [`contracts/`](../../contracts/describe.json) holds the generated form of each one that the program's types state, committed and never written by hand.
- **envelope**: the one JSON object that every command answers, on one line. It is `Answered` or `Refused`: `ok`, `command` and `args`; then `result`, or `error` and `fix`; then `next_actions`.
- **refusal**: what an envelope holds as its `error` where the command did not do what was asked: its `code`, a `message`, `retryable`, and where they apply a `reason` and `details`.
- **code**: the one word of a refusal that a caller branches on, from a set that may grow. The exit status and whether to retry follow from it. `usage`: the command line names no command, or gives one what it does not take; `NotACase`, written not_a_case: a line of input is no case that can be read; `UnknownRule`, written unknown_rule: a case names a rule that the program does not know.
- **case answer**: what `dev cases` answers for one case, in the case's own keys: `rule`, and `ok` with the answer, or `raised` with its `error` and `message`. The result of `dev cases` is the list of them, in the order of the lines.
- **next action**: a command that can be run next: its `command`, a `description` in one sentence, and its `params` where the command has placeholders.
- **placeholder**: a part of a next action's command that the caller fills. `params` says of each what it takes: a `value` that the answer knows, a `default`, the only values, as `enum`, and a `description`. A `value` and a `default` are each a **scalar**: one word of a command line, a whole number or a text.
- **description (of the program)**: what `describe` answers, which is what the program says of itself: its `name`, its `version`, its `rows`, its `contexts` and its `layers`. The type is `Description`; a `description` in small letters is the sentence of a next action or of a placeholder.

Reads from other parts: command, case and rule, which the hub of [`cli/`](../cli/AGENTS.md) owns; row and layer, which the hub of [`crates/`](../AGENTS.md) owns; and context, which [`docs/spec/contexts.md`](../../docs/spec/contexts.md) states. Each keeps its owner's sense, and the crate imports none of them.

Never says: lane; ledger.

## Commands

```sh
cargo xtask gen  # writes each file of contracts/ from its type
cargo xtask gen --check  # writes nothing, and names each file that is stale
cargo test --package firstorder-wire  # the crate's tests
```

## Pointers

- [`writing-clis`](../../.agents/skills/writing-clis/SKILL.md), how a command fills these shapes: [`the-answer.md`](../../.agents/skills/writing-clis/references/the-answer.md) and [`refusals-and-exits.md`](../../.agents/skills/writing-clis/references/refusals-and-exits.md)
- [`a-change.md`](../../.agents/skills/writing-the-specification/references/a-change.md#a-published-shape), the order of a change to a shape
