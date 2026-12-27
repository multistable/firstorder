The published language: every shape that leaves the program.

The row `wire`: this crate, the package `firstorder-wire`, with the schemas that other languages read the shapes by.

## Rules

- **The types here, and the table of the endpoints, are the source, and each file of [`contracts/`](../../contracts/describe.json) is written from them by `cargo xtask gen`, never by hand,** so that no other language reads what the code does not say. Held by the check `gen` and the test `each_committed_contract_is_what_its_type_writes`.
- **A published shape only grows:** no field and no known value is taken away or retyped, no field of a published type is newly required, and what an absent field means and how a value is written never change, so that an older reader reads a newer answer and an older writer still writes one. Held by OUT-003, the last two by review; [`a-change.md`](../../.agents/skills/writing-the-specification/references/a-change.md#a-published-shape) says how a shape changes, a narrowing too.
- **A type, a code or a field enters here in the change whose code first answers it, and a maker in the change that first calls it, never ahead,** so that nothing is here that no code uses; one published before this rule waits for the code that answers it. Held by review.
- **A set that may grow is an enum here and any text in its schema,** so that the code matches it in full and a reader takes one that a newer program wrote: [`types.md`](../../.agents/skills/coding-style/references/types.md#a-set-that-may-grow-says-so). What the program writes holds it in `Open`; a command (to the board) takes the enum, refusing another as invalid. Held by the tests `each_set_that_may_grow_is_open_in_every_contract`; `a_reader_keeps_each_value_that_it_does_not_know` and `a_command_refuses_a_value_that_it_does_not_know`; and `the_schema_admits_what_a_newer_program_may_say`, for `describe`.
- **A sum whose cases may grow is published open:** its tag any text, with the known values, and each case's shape a definition named for the case; a sum whose case a path names publishes the definitions alone, and a sum inside a shape names each case's definition for the sum and the case, as `Target.card`. One written as a field named for its case is an object of one field, of any name, or any text where a case is a word: `To`, `At`. The next such sum takes the form of `To`, by `open_keyed` on its type; those published stay. So a new case is growth. Held by the tests `the_known_kinds_are_the_briefs_each_with_a_definition_and_a_sample`, `the_commands_are_the_briefs_each_with_a_definition`, `a_link_points_at_a_card_or_an_address_and_a_newer_form_is_kept`, `a_holder_of_another_sort_is_kept_and_a_malformed_one_is_refused` and `whom_a_grant_is_to_and_its_place_are_kept_when_newer_and_refused_when_malformed`.
- **A whole number is published with the bounds of what its type reads, never past 2^53 − 1,** so that the schema admits no whole number the code refuses, and a reader that holds numbers as doubles holds each exactly. It still admits `14400.0`, which JSON Schema counts whole and the code refuses; an envelope's scalar stays unbounded. Held by the test `each_whole_number_in_a_contract_is_bounded_as_its_type_reads_it`.
- **A field that a shape may leave out is absent, never null,** in what the program writes and its schema. Held by the tests `every_published_root_writes_no_null`, over the samples of each root that `generated` lists but the API's document, which is no shape, and `a_field_that_may_be_left_out_is_never_null`, for the log's schema.
- **This crate imports nothing of the workspace,** so that whatever speaks the language needs nothing else of the program. Held by MAP-001.
- **The rows, contexts and layers that the program answers are the map's, with the map's sentences,** so that the program never answers a part the map lacks. Held by the test `the_answer_and_the_map_agree`, which also holds the schema's known values.
- **A shape's name and each of its fields enter `## Language` below, and the object's [in its hub](src/object/AGENTS.md), before the code says them,** so that a word has one definition. Held by review.

## Map

<!-- begin generated map -->
- [`src/object/`](src/object/AGENTS.md): the configured objects of the published language: the shape that every object has, whatever its collection, and a client's write of one.
<!-- end generated map -->
- [`src/lib.rs`](src/lib.rs): its modules, each saying in its file what it holds; [`examples/schemas.rs`](examples/schemas.rs) writes `contracts/`.

## Language

Owns:

- **published language**: the shapes that leave the program, each stated by a type here and by the schema it writes. A **shape** is one of them.
- **contract**: what firstorder publishes and keeps; [`contracts/`](../../contracts/describe.json) holds the generated form of each that this crate states.
- **address (of an endpoint)**: where a router mounts one: its method and its path, whose parts in braces a caller fills. The endpoints of a card's commands share one. `Address`.
- **row (of the endpoints' table)**: one endpoint, `Endpoint`: its **collection (of an endpoint)**, `cards`, which holds no object, or `settings`, which holds one; its **act (of an endpoint)** there, a command's name or `read`; its address; and what it asks, takes and answers.
- **envelope**: the one JSON object that every command answers, on one line, `Answered` or `Refused`: `ok`, `command` and `args`; then `result`, or `error` and `fix`; then `next_actions`.
- **refusal**: what an envelope holds as its `error` where the command did not do as asked: its `code`, its `class`, a `message`, `retryable`, and where they apply `details` and a `reason`.
- **code**: the one word of a refusal that a caller branches on, from a set that may grow; `Code` gives each its sentence.
- **reason (of a refusal)**: a finer cause where the code groups several.
- **problem**: one thing wrong with what a judge refused: its `file`, where there is one; its `location`: `whole`, `text` with a `line` and a `column`, or `value` with a `pointer`; a `message`; and its `code`, where its judge has one for each. A judge that finds every problem refuses once, its `details` the `problems`, by the first one's code where each has one. `Problem`, `Location`, `Problems`.
- **class (of a refusal)**: the group of codes that a caller treats alike, from a set that may grow, `Class`, which follows from the code; the exit and HTTP statuses and whether to retry follow from it. Absent from an older program's refusal.
- **entry**: one line of the log as it leaves the program: its `seq` in the whole log; its spot; `at`; the `actor`; `via`; its event's `kind` and `payload`; the number of the `policy` that judged it; and its `cause`, the `seq` of the line that led to it.
- **spot (of an entry)**: the card a line is about and its revision after it, `card` and `revision`: both, or neither on a line about the install. `Spot`.
- **payload (of an entry)**: the fields of what happened, as its kind has them, which the definition named for the kind states. A card's or a comment's own words are its `body`, which the board states.
- **v (of a stored payload)**: which shape of its kind the store wrote a payload in, from 1; `Event::KINDS` gives it to the store, and no entry carries it.
- **via**: the door an act came through, from a set that may grow.
- **open value**: a value of a set that may grow, as a reader keeps it: a case that the program knows, or a newer program's, kept as it came. `Open`, read for each set that says by `Grows` how its unknown values are written.
- **sample**: a value that a type here gives through `Sample`: one or more for each case, which together leave out each field that may be left out.
- **case answer**: what `dev cases` answers for each case, in the lines' order and the case's own keys: `rule`, and `ok` with the answer, or `raised` with its `error` and `message`.
- **forge answer**: `dev read`'s answer for one pull: `ForgeAnswer`.
- **next action**: a command to run next: `command`, a one-sentence `description`, and `params` where it has placeholders.
- **placeholder**: a part of a next action's command that the caller fills. `params` says of each what it takes: a `value` that the answer knows, a `default`, the only values, as `enum`, and a `description`. A `value` and a `default` are each a **scalar**: one word of a command line, a whole number or a text.
- **description (of the program)**: what `describe` answers, `Description`: `name`, `version`, `rows`, `contexts` and `layers`; a `description` in small letters is a next action's or a placeholder's sentence.
- **listing (of commands)**: `Listing`: `listed`, each a `Listed` of `words`, `level`, and a command's `says` or a group's `commands`; and `more`, past `Listing::MOST`. Flow's page owns **listed (of a claim)** and flow's `Listing`, another sense.
- **served**: what `serve` answers last, `Served`: `listened` and `policy`. A **saying** is a line before it, `Saying`, sorted under `said`: where it listens, then each stand-by.
- **credentials (file)**: what `--first-token` writes, `Credentials`, as TOML: `url`, `token`.

Reads from other parts: command, case, rule, level (of a command) and group (of commands), which [`cli/cli/`](../cli/cli/AGENTS.md)'s hub owns; log, event, command (to the board), endpoint, policy, policy file, problem (of a policy) and checked (policy), which [`board.md`](../../docs/spec/board.md) states, and a context's shapes' words, which its page states; caller, kind (of session), organisation, token and permission, which [`access.md`](../../docs/spec/access.md) states, and a policy file's words, which the context that judges each states; engine, lease and stand by, which [`flow.md`](../../docs/spec/flow.md) states; row and layer, which [`crates/`](../AGENTS.md)'s hub owns; and context, which [`contexts.md`](../../docs/spec/contexts.md) states. Each keeps its owner's sense.

Never says: lane; ledger.

## Commands

```sh
cargo xtask gen
cargo xtask gen --check  # writes nothing
cargo test --package firstorder-wire
```

## Pointers

- [`writing-clis`](../../.agents/skills/writing-clis/SKILL.md): how a command fills these shapes.
