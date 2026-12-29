The published language: every shape that leaves the program.

The row `wire`: this crate, the package `firstorder-wire`.

## Rules

- **The types here, and the table of the endpoints, are the source, and each file of [`contracts/`](../../contracts/describe.json) is written from them by `cargo xtask gen`, never by hand,** so that no other language reads what the code does not say. Held by the check `gen` and the test `each_committed_contract_is_what_its_type_writes`.
- **A published shape only grows:** no field and no known value is taken away or retyped, no field of a published type is newly required, and what an absent field means and how a value is written never change, so that older readers and writers go on. Held by OUT-003, the last two by review; [`a-change.md`](../../.agents/skills/writing-the-specification/references/a-change.md#a-published-shape) says how a shape changes, a narrowing too.
- **A type, a code or a field enters here in the change whose code first answers it, and a maker in the change that first calls it, never ahead,** so that nothing new is here that no code uses. Held by review.
- **A set that may grow is an enum here and any text in its schema,** so that the code matches it in full and a reader takes one that a newer program wrote: [`types.md`](../../.agents/skills/coding-style/references/types.md#a-set-that-may-grow-says-so). What the program writes holds it in `Open`; a command (to the board) takes the enum, refusing another as invalid. Held by the tests `each_set_that_may_grow_is_open_in_every_contract`; `a_reader_keeps_each_value_that_it_does_not_know` and `a_command_refuses_a_value_that_it_does_not_know`; and `the_schema_admits_what_a_newer_program_may_say`, for `describe`.
- **A sum whose cases may grow is published open,** in the form that [`open.rs`](src/open.rs) states: tagged, or one field named for its case, as `To` and `At`; one whose case a path names publishes its cases' definitions alone. The next such sum takes the form of `To`, by `open_keyed` on its type; those published stay. Held by the tests `the_known_kinds_are_the_briefs_each_with_a_definition_and_a_sample`, `the_commands_are_the_briefs_each_with_a_definition`, `a_link_points_at_a_card_or_an_address_and_a_newer_form_is_kept`, `a_holder_of_another_sort_is_kept_and_a_malformed_one_is_refused` and `whom_a_grant_is_to_and_its_place_are_kept_when_newer_and_refused_when_malformed`.
- **A whole number is published with the bounds of what its type reads, never past 2^53 − 1,** so that the schema admits no whole number the code refuses, and a reader that holds numbers as doubles holds each exactly. It still admits `14400.0`, whole to JSON Schema and refused by the code; an envelope's scalar stays unbounded. Held by the test `each_whole_number_in_a_contract_is_bounded_as_its_type_reads_it`.
- **A field that a shape may leave out is absent, never null,** in what the program writes and its schema. Held by the tests `every_published_root_writes_no_null`, over each root's samples, and `a_field_that_may_be_left_out_is_never_null`, for the log's schema.
- **This crate imports nothing of the workspace,** so that whatever speaks the language needs nothing else of the program. Held by MAP-001.
- **The rows, contexts and layers that the program answers are the map's, with the map's sentences,** so that the program never answers a part the map lacks. Held by the test `the_answer_and_the_map_agree`.
- **A shape's name and each of its fields enter `## Language` below, and the object's [in its hub](src/object/AGENTS.md), before the code says them,** so that a word has one definition. Held by review.

## Map

<!-- begin generated map -->
- [`src/object/`](src/object/AGENTS.md): the configured objects of the published language: the shape that every object has, whatever its collection, and a client's write of one.
<!-- end generated map -->
- [`src/lib.rs`](src/lib.rs): its modules, each saying what it holds; [`examples/schemas.rs`](examples/schemas.rs) writes `contracts/`.

## Language

Owns:

- **published language**: the shapes that leave the program, each stated by a type here and by the schema it writes. A **shape** is one of them.
- **contract**: what firstorder publishes and keeps; [`contracts/`](../../contracts/describe.json) holds the generated form of each that this crate states.
- **address (of an endpoint)**: where a router mounts one: its method and its path, whose parts in braces a caller fills. The endpoints of a card's commands share one. `Address`.
- **row (of the endpoints' table)**: one endpoint, `Endpoint`: its **collection (of an endpoint)**, `cards`, `pools` or the object `settings`; its **act (of an endpoint)** there, a command's name, `read`, or a call of a pool's, as `runner-claim`; its address; and what it asks, takes and answers.
- **envelope**: the one JSON object that every command answers, on one line, `Answered` or `Refused`: `ok`, `command` and `args`; then `result`, or `error` and `fix`; then `next_actions`.
- **refusal**: what an envelope holds as its `error` where the command did not do as asked: its `code`, its `class`, a `message`, `retryable`, and any `details` and `reason`.
- **code**: the one word of a refusal that a caller branches on, from a set that may grow; `Code` gives each its sentence.
- **reason (of a refusal)**: a finer cause where the code groups several.
- **problem**: one thing wrong with what a judge refused: any `file`; its `location`: `whole`, `text` with a `line` and a `column`, or `value` with a `pointer`; a `message`; and its `code`, where its judge has one for each. `Problem`, `Location`; and `Problems`, the `problems` that one refusal says together, as its `details`.
- **class (of a refusal)**: the group of codes that a caller treats alike, from a set that may grow, `Class`, which follows from the code; the exit and HTTP statuses and whether to retry follow from it.
- **entry**: one line of the log as it leaves the program: its `seq` in the whole log; its spot; `at`; the `actor`; `via`; its event's `kind` and `payload`; the number of the `policy` that judged it; and its `cause`, the `seq` of the line that led to it.
- **spot (of an entry)**: the card a line is about and its revision after it, `card` and `revision`: both, or neither on one about the organisation. `Spot`.
- **payload (of an entry)**: the fields of what happened, as its kind has them, which the definition named for the kind states. A card's or a comment's own words are its `body`, which the board states.
- **v (of a stored payload)**: which shape of its kind the store wrote a payload in, from 1; `Event::KINDS` gives it to the store, and no entry carries it.
- **via**: the door an act came through, from a set that may grow.
- **open value**: a value of a set that may grow, as a reader keeps it: a case that the program knows, or a newer program's, as it came. `Open`, read as the set's `Grows` says.
- **sample**: a value that a type here gives through `Sample`: one or more for each case, which together leave out each field that may be left out.
- **case answer**: what `dev cases` answers for each case, in the lines' order and the case's own keys: `rule`, and `ok` with the answer, or `raised` with its `error` and `message`.
- **forge answer**: `dev read`'s for a pull: `ForgeAnswer`.
- **next action**: a command to run next: `command`, a one-sentence `description`, and `params` where it has placeholders.
- **placeholder**: a part of a next action's command that the caller fills. `params` says of each what it takes: a `value` that the answer knows, a `default`, the only values, as `enum`, and a `description`. A `value` or `default` is a **scalar**: one word of a command line, a whole number or a text.
- **description (of the program)**: what `describe` answers, `Description`: `name`, `version`, `rows`, `contexts`, `layers`, any `command` asked.
- **command (told whole)**: that `command`, `CommandWhole`: its `words`, what it `says`, what it takes, as the phrase `given`, `places`, `flags` and any `either`, its `effect`, `level`, `reversible`, `external` and `examples`. `CommandPlace`, `CommandFlag`: a `name`, whether `required`, any `valid` and `written`; a place's `what` and whether it is `repeated`, a flag's `takes_value`. `CommandEither`: `one` flag, the `other`, and the `name` that an answer prints either under.
- **listing (of commands)**: `Listing`: `listed`, each a `Listed` of `words`, `level`, and a command's `says` or a group's `commands`; and `more`, past its `MOST`. Flow's page owns **listed (of a claim)**.
- **served**: `serve`'s answer, `Served`: any `listened`. **up (its answer)**: `Up`: `listened`, `organisation`, `person`, its admin. **saying**: a line before either, by `said`: `Saying`, `Whom`; first `listening` or `beating`.
- **migrated**: `migrate`'s answer, `Migrated`: ids `made` and `kept`.
- **organisations (listed)**: `org list`'s answer, `Organisations`: `organisations`, each a `KeptOrganisation` of `id`, `made` and any `removed`; and `after`, the last id, past its `MOST`.
- **credentials (file)**: as TOML, `url` and `token`, `Credentials`, and any `others`: `CredentialsFile`.

Reads from other parts, each word in its owner's sense: from [`cli/cli/`](../cli/cli/AGENTS.md)'s hub, command, case, rule, flag, choice, written (of a word), either (of a form), group (of commands), and effect, level, reversible and external (of a command); from [`board.md`](../../docs/spec/board.md), log, event, command (to the board), endpoint, policy, policy file, problem (of a policy) and checked (policy); from a context's page, its shapes' words and those of each policy file that it judges; from [`access.md`](../../docs/spec/access.md), caller, kind (of session), organisation, token and permission; from [`flow.md`](../../docs/spec/flow.md), engine, beat, lease and stand by; from [`crates/`](../AGENTS.md)'s hub, row and layer; and from [`contexts.md`](../../docs/spec/contexts.md), context.

Never says: lane; ledger.

## Commands

```sh
cargo xtask gen
pnpm --dir typescript/firstorder run generate
cargo test --package firstorder-wire
```

## Pointers

- [`writing-clis`](../../.agents/skills/writing-clis/SKILL.md): how a command fills these shapes.
