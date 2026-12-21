The published language: every shape that leaves the program.

The row `wire`, which is this one crate, the package `firstorder-wire`, with the schemas that other languages read the shapes by.

## Rules

- **The types here are the source, and each file of [`contracts/`](../../contracts/describe.json) is written from them by `cargo xtask gen`, never by hand,** so that no other language reads what the code does not say. Held by the check `gen`, and by the test `the_committed_schema_is_what_the_type_says`.
- **A published shape only grows:** no field and no known value is taken away or retyped, no field of a published type is newly required, and what an absent field means and how a value is written never change, so that an older reader still reads a newer answer and an older writer still writes one. Held by OUT-003, the last two by review; [`a-change.md`](../../.agents/skills/writing-the-specification/references/a-change.md#a-published-shape) says how a shape changes.
- **A type, a code or a field enters here in the change whose code first answers it, and a maker in the change that first calls it, never ahead,** so that nothing is here that no code uses; what was published before this rule waits for the code that answers it. Held by review.
- **A set that may grow is an enum here and any text in its schema,** so that the code matches it in full and a reader takes a value that a newer program wrote: [`types.md`](../../.agents/skills/coding-style/references/types.md#a-set-that-may-grow-says-so). What the program writes holds it in `Open`; a command (to the board) takes the enum, and refuses one as invalid. Held by the tests `each_set_that_may_grow_is_open_in_every_contract`; `a_reader_keeps_each_value_that_it_does_not_know` and `a_command_refuses_a_value_that_it_does_not_know`; and `the_schema_admits_what_a_newer_program_may_say`, for `describe`, in `crates/hosts/`.
- **A sum whose cases may grow is published open:** its tag any text, with the known values, and each case's shape a definition named for the case; a sum whose name is its route publishes the definitions alone, and a sum inside a shape names each case's definition for the sum and the case, as `Target.card` and `Holder.person`. So a new case is growth, and the Rust sum stays closed. Held by the tests `the_known_kinds_are_the_briefs_each_with_a_definition_and_a_sample`, `the_commands_are_the_briefs_each_with_a_definition`, `a_link_points_at_a_card_or_an_address_and_a_newer_form_is_kept` and `a_holder_of_another_sort_is_kept_and_a_malformed_one_is_refused`.
- **A whole number is published with the bounds of what its type reads, never past 2^53 − 1,** so that the schema admits no whole number that the code refuses, and a reader that holds numbers as doubles holds each exactly. It still admits one written with a fraction, as `14400.0`, which JSON Schema counts as whole and the code refuses; an envelope's scalar stays unbounded. Held by the test `each_whole_number_in_a_contract_is_bounded_as_its_type_reads_it`.
- **A field that a shape may leave out is absent, never null,** in what the program writes and in its schema alike. Held by the tests `each_optional_field_is_left_out_by_a_sample_and_none_writes_null`, `each_shape_with_its_optional_fields_left_out_writes_none_of_them` and `a_field_that_may_be_left_out_is_never_null`.
- **This crate imports nothing of the workspace,** so that whatever speaks the language needs nothing else of the program. Held by MAP-001.
- **The rows, the contexts and the layers that the program answers are the map's, with the map's sentences,** so that the program never answers a part that the map lacks. Held by the test `the_answer_and_the_map_agree`, which also holds the schema's known values to the answer's and to those that its list `KEPT` names.
- **A shape's name and each of its fields enter `## Language` below before the code says them,** so that a word has one definition. Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/envelope.rs`](src/envelope.rs), [`src/refusal.rs`](src/refusal.rs), [`src/next.rs`](src/next.rs) and [`src/description.rs`](src/description.rs): an answer's shapes, with a refusal's code and class.
- [`src/log/`](src/log/): the log's entry and the one sum of its events, above the contexts' modules.
- [`src/board.rs`](src/board.rs), [`src/flow.rs`](src/flow.rs) and [`src/landing/`](src/landing/): each context's shapes, its events' payloads among them; the board's commands; and the ids, names and values that they refer to.
- [`src/access.rs`](src/access.rs): the caller. [`src/policy.rs`](src/policy.rs): the policy as read, and what `policy check` answers.
- [`src/time.rs`](src/time.rs): an instant. [`src/sample.rs`](src/sample.rs): the samples of the shapes.
- [`src/cases.rs`](src/cases.rs): what `dev cases` answers. [`src/endpoints/`](src/endpoints/): the board's endpoints, their headers and their limits.
- [`src/map.rs`](src/map.rs): the map's rows, contexts and layers, as the program names them.
- [`src/open.rs`](src/open.rs): how a set or a sum that may grow is published, and read.
- [`src/generated.rs`](src/generated.rs): the files written from the types, which [`examples/schemas.rs`](examples/schemas.rs) writes.

## Language

Owns:

- **published language**: the shapes that leave the program, each stated by a type of this crate and by the schema that the type writes. A **shape** is one of them.
- **contract**: what the project publishes and keeps; [`contracts/`](../../contracts/describe.json) holds the generated form of each one that the program's types state.
- **envelope**: the one JSON object that every command answers, on one line. It is `Answered` or `Refused`: `ok`, `command` and `args`; then `result`, or `error` and `fix`; then `next_actions`.
- **refusal**: what an envelope holds as its `error` where the command did not do what was asked: its `code`, its `class`, a `message`, `retryable`, and where they apply `details` and a `reason`.
- **code**: the one word of a refusal that a caller branches on, from a set that may grow; `Code` gives each its sentence, which the schema publishes.
- **reason (of a refusal)**: a finer cause where the code groups several.
- **class (of a refusal)**: the group of codes that a caller treats alike, from a set that may grow, which follows from the code, as `Class` lists; the exit status, the HTTP status and whether to retry follow from it. Absent from an older program's refusal.
- **entry**: one line of the log as it leaves the program: its `seq` in the whole log; its spot, as `card` and `revision`; `at`; the `actor`; `via`; its event's `kind` and `payload`; the number of the `policy` that judged it; and its `cause`, the `seq` of the line that led to it.
- **spot (of an entry)**: the card that a line is about and the card's revision after it, written as `card` and `revision`: both or neither, and neither on a line about the install. `Spot` in the code.
- **payload (of an entry)**: the fields of what happened, as its kind has them, which the definition named for the kind states. A card's or a comment's own words are its `body`, which the board states.
- **v (of a stored payload)**: which shape of its kind the store wrote a payload in, from 1; `Event::KINDS` gives it to the store, and no entry carries it.
- **via**: the door that an act came through, from a set that may grow.
- **open value**: a value of a set that may grow, as a reader keeps it: a case that the program knows, or one that a newer program wrote, kept as it came. `Open` in the code, read for each set that says how its unknown values are written, by `Grows`.
- **sample**: a value that a type of this crate gives through `Sample`, published or the policy's: one or more for each case, which together leave out each field that the case may leave out.
- **case answer**: what `dev cases` answers for one case, in the case's own keys: `rule`, and `ok` with the answer, or `raised` with its `error` and `message`. The result of `dev cases` is the list of them, in the order of the lines.
- **next action**: a command that can be run next: its `command`, a `description` in one sentence, and its `params` where the command has placeholders.
- **placeholder**: a part of a next action's command that the caller fills. `params` says of each what it takes: a `value` that the answer knows, a `default`, the only values, as `enum`, and a `description`. A `value` and a `default` are each a **scalar**: one word of a command line, a whole number or a text.
- **description (of the program)**: what `describe` answers, the program's own `name`, `version`, `rows`, `contexts` and `layers`. The type is `Description`; a `description` in small letters is the sentence of a next action or of a placeholder.
- **served**: what `serve` answers once stopped, `Served`: the address `listened` on, and the number of the `policy` taken.
- **credentials (file)**: what `serve --first-token` writes, `Credentials`, as TOML: `url` and `token`.

Reads from other parts: command, case and rule, which the hub of [`cli/`](../cli/AGENTS.md) owns; log, event, command (to the board), endpoint, card view, policy, policy file, problem (of a policy) and checked (policy), which [`docs/spec/board.md`](../../docs/spec/board.md) states, and a context's shapes' words, which its page states; caller, kind (of session) and token, which [`access.md`](../../docs/spec/access.md) states, and a policy file's words, which the context that judges each states; row and layer, which the hub of [`crates/`](../AGENTS.md) owns; and context, which [`docs/spec/contexts.md`](../../docs/spec/contexts.md) states. Each keeps its owner's sense, and the crate imports none of them.

Never says: lane; ledger.

## Commands

```sh
cargo xtask gen  # writes each file of contracts/ from its type
cargo xtask gen --check  # writes nothing, and names each file that is stale
cargo test --package firstorder-wire  # the crate's tests
```

## Pointers

- [`writing-clis`](../../.agents/skills/writing-clis/SKILL.md), how a command fills these shapes: [`the-answer.md`](../../.agents/skills/writing-clis/references/the-answer.md) and [`refusals-and-exits.md`](../../.agents/skills/writing-clis/references/refusals-and-exits.md)
