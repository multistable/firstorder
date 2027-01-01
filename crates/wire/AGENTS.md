The published language: every shape that leaves the program.

The row `wire`: this crate, the package `firstorder-wire`.

## Rules

- **The types here, and the table of the endpoints, are the source, and each file of [`contracts/`](../../contracts/describe.json) is written from them by `cargo xtask gen`, never by hand,** so that no other language reads what the code does not say. Held by the check `gen` and `each_committed_contract_is_what_its_type_writes`.
- **A published shape only grows,** as OUT-003 says whole, and what an absent field means and how a value is written never change, so that older readers and writers go on. Held by OUT-003, the last two by review; [`a-change.md`](../../.agents/skills/writing-the-specification/references/a-change.md#a-published-shape) says how.
- **A type, a code or a field enters here in the change whose code first answers it, and a maker in the change that first calls it, never ahead,** so that nothing new is here that no code uses. Held by review.
- **A set that may grow is an enum here and any text in its schema,** so that the code matches it in full and a reader takes one that a newer program wrote: [`types.md`](../../.agents/skills/coding-style/references/types.md#a-set-that-may-grow-says-so), and `src/open.rs`. Held by `each_set_that_may_grow_is_open_in_every_contract`; `a_reader_keeps_each_value_that_it_does_not_know` and `a_command_refuses_a_value_that_it_does_not_know`; and `the_schema_admits_what_a_newer_program_may_say`.
- **A sum whose cases may grow is published open,** in a form of `src/open.rs`, the next in that of `To`, by `open_keyed`; the commands' as `generated::commands` says. Held by `the_known_kinds_are_the_briefs_each_with_a_definition_and_a_sample`, `the_commands_are_the_briefs_each_with_a_definition`, `a_link_points_at_a_card_or_an_address_and_a_newer_form_is_kept`, `a_holder_of_another_sort_is_kept_and_a_malformed_one_is_refused`, `a_line_of_the_feed_is_published_open`, `what_waits_of_another_sort_is_kept_and_a_malformed_one_is_refused`, `whom_a_grant_is_to_and_its_place_are_kept_when_newer_and_refused_when_malformed` and `what_a_proof_says_is_kept_when_newer_and_refused_of_a_command_or_when_malformed`.
- **A whole number is published with the bounds of what its type reads, never past 2^53 − 1,** so that the schema admits none the code refuses, but one written `14400.0`, and a reader of doubles holds each exactly; an envelope's scalar stays unbounded. Held by `each_whole_number_in_a_contract_is_bounded` and `a_lines_whole_numbers_are_read_as_its_contract_bounds_them`.
- **A field that a shape may leave out is absent, never null,** in what is written and its schema. Held by `every_published_root_writes_no_null` and `a_field_that_may_be_left_out_is_never_null`.
- **This crate imports nothing of the workspace,** so that whatever speaks the language needs nothing else. Held by MAP-001.
- **The rows, contexts and layers that the program answers are the map's, with the map's sentences,** so that it answers no part the map lacks. Held by `the_answer_and_the_map_agree`.
- **A shape's name and each of its fields enter `## Language` below, and the object's, the log's and those of `src/serve/` in their module's hub, before the code says them,** so that a word has one definition. Held by review.

## Map

<!-- begin generated map -->
- [`src/log/`](src/log/AGENTS.md): the log as it leaves the program: its entries, and the feed's lines and page.
- [`src/object/`](src/object/AGENTS.md): the configured objects of the published language: the shape that every object has, whatever its collection, and a client's write of one.
- [`src/serve/`](src/serve/AGENTS.md): what `serve`, `up`, `smoke`, `doctor` and `/readyz` say, the credentials file, and an attempt's token.
<!-- end generated map -->
- [`src/lib.rs`](src/lib.rs): its modules.

## Language

Owns:

- **published language**: the shapes that leave the program, each a **shape**, stated by a type here and by the schema it writes.
- **contract**: what firstorder publishes and keeps; `contracts/` holds the generated form of each stated here.
- **address (of an endpoint)**: where a router mounts one: its method and its path, whose parts in braces a caller fills. `Address`.
- **row (of the endpoints' table)**: one endpoint, `Endpoint`: its **collection (of an endpoint)**, as `cards`; its **act (of an endpoint)** there, as `read` or `runner-claim`; its address; the permissions that it asks, the credentials that open it, the word that it **answers as**, its envelope's `command`, and what it takes and answers.
- **envelope**: the one JSON object that every command answers, on one line, `Answered` or `Refused`: `ok`, `command` and `args`; then `result`, or `error` and `fix`; then `next_actions`.
- **refusal**: an envelope's `error`, where the command did not do as asked: its `code`, `class`, `message`, `retryable`, and any `details` and `reason`.
- **code**: the one word of a refusal a caller branches on, from a set that may grow; `Code` gives each its sentence.
- **reason (of a refusal)**: a finer cause where the code groups several, and never one of its `details`.
- **problem**: one thing wrong with what a judge refused: any `file`; its `location`: `whole`, `text` with a `line` and a `column`, or `value` with a `pointer`; a `message`; and its `code`, where its judge has one for each. `Problem`, `Location`; and `Problems`, the `problems` that one refusal says together, as its `details`.
- **class (of a refusal)**: the group of codes that a caller treats alike, from a set that may grow, `Class`, which follows from the code; from it follow the exit and HTTP statuses and whether to retry.
- **via**: the door of an act, from a set that may grow.
- **open value**: a value of a set that may grow, as a reader keeps it: a case that the program knows, or a newer program's, as it came. `Open`, read as the set's `Grows` says.
- **sample**: a value that a type gives through `Sample`: one or more for each case, which together leave out each optional field.
- **case answer**: `dev cases`'s answer for each case, in the lines' order and the case's own keys: `rule`, and `ok` with the answer, or `raised` with its `error` and `message`.
- **forge answer**: `dev read`'s for a pull: `ForgeAnswer`.
- **next action**: a command to run next: `command`, a one-sentence `description`, and `params` where it has placeholders.
- **placeholder**: a part of a next action's command the caller fills. `params` says what each takes: a `value` that the answer knows, a `default`, the only values, as `enum`, and a `description`. A `value` or `default` is a **scalar**: one word of a command line, a whole number or a text.
- **description (of the program)**: `describe`'s answer, `Description`: `name`, `version`, `rows`, `contexts`, `layers`, any `command` asked.
- **command (told whole)**: that `command`, `CommandWhole`: its `words`, what it `says`, what it takes, as the phrase `given`, `places`, `flags` and any `either`, its `effect`, `level`, `reversible`, `external` and `examples`. `CommandPlace`, `CommandFlag`: a `name`, whether `required`, any `valid` and `written`; a place's `what`, a flag's `takes_value`, and whether either is `repeated`. `CommandEither`: `one` flag, the `other`, and the `name` that an answer prints either under.
- **listing (of commands)**: `Listing`: `listed`, each a `Listed` of `words`, `level`, and a command's `says` or a group's `commands`; and `more`, past its `MOST`. Flow's page owns **listed (of a claim)**.
- **skill shown**: `skill show`'s answer, `SkillShown`: `name`, the stamp's `version`, and the page, `text`.
- **skill installed**: `skill install`'s, `SkillInstalled`: `name`, `version`, the `file` written and any `replaced`, the version that stood there.
- **migrated**: `migrate`'s answer, `Migrated`: ids `made` and `kept`.
- **invited**: `org invite`'s answer, `OrgInvited`: the `organisation`, the `member`, their `address`, the `file` that holds their code, which the answer never does, and when the code `ends`.
- **organisations (listed)**: `org list`'s answer, `Organisations`: `organisations`, each a `KeptOrganisation` of `id`, `made` and any `removed`; and `after`, the last id, past its `MOST`.
- **automation made**: `automation create`'s answer, `AutomationMade`: the `organisation`, the automation's `id` and its `actor`, and never its token.
- **page (of a list)**: `Page`: its `items`, their `count`, the `total` there are, whether `truncated`, any `after` for the next, and, cut or empty, `guidance`.
- **permission (published)**: `PublishedPermission`: a `permission`, and whether it is `personal`, of the `configuration` and given `by_relation`.
- **policy (told whole)**: the policy in force as it was written, `PolicyWhole`: its `number`, and `files`, each file's text by its name.
- **signature (of a message)**: what a key made of it, `Signature`; **unsigned**, where none was made, `Unsigned`. The port `KnownKeys` checks by each key it knows, named by its **id (of a key)**, `KeyId`; `Signatures` signs too. It leaves as a field of a signed order, and within an attempt's token.

Reads from others, each in its owner's sense: [`cli/cli/`](../cli/cli/AGENTS.md)'s hub, command, case, rule, flag, choice, written (of a word), either (of a form), group (of commands), and effect, level, reversible and external (of a command); its [`src/`](../cli/cli/src/AGENTS.md)'s, skill (of the program) and stamp (of a skill); [`board.md`](../../docs/spec/board.md), log, feed, event, command (to the board), endpoint, policy, policy file, problem (of a policy) and checked (policy); a context's page, its shapes' words and those of each policy file that it judges; [`access.md`](../../docs/spec/access.md), automation, caller, kind (of session), organisation, member (of an organisation), code (of an invitation), token and permission; [`flow.md`](../../docs/spec/flow.md), engine; [`crates/`](../AGENTS.md)'s hub, row and layer; and [`contexts.md`](../../docs/spec/contexts.md), context.

Never says: lane; ledger.

## Commands

```sh
cargo xtask gen
pnpm --dir typescript/firstorder run generate
cargo test --package firstorder-wire
```

## Pointers

- [`writing-clis`](../../.agents/skills/writing-clis/SKILL.md): how a command fills these shapes.
