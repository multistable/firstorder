---
name: coding-style
description: "How code is written in this repository, with the mechanics for Rust: what the types say (closed sets, a machine as one value, ids and units, a set that may grow), failures and refusals, lints and suppressions, sizes, documentation and messages. Use when you plan, write or review Rust here, before you edit any .rs file or a manifest's lints, when `cargo xtask verify` prints a finding of clippy, rustdoc, rustfmt or a rule of ours, and when unsure how to type, document, bound or silence something."
---

# Coding style

How code is written here. This file is an index: what to do before you write, which reference to open, and each rule in one line with what holds it.

A rule states its principle once, in words that hold for any language, and its mechanics for Rust stand beside it. Each rule ends with what holds it: a rule of ours by its id, a lint or a check by its name, a test, or review. A rule that review holds is no less the rule.

## Before you write anything

1. **Place the code first,** with [`architecture`](../architecture/SKILL.md).
2. **Open the reference of each family that the change touches,** from the table below, and the exemplar that the rule names. Match the exemplar.
3. **Write the test with the code,** as [`writing-tests`](../writing-tests/SKILL.md) says: a change of behaviour owes a test that was seen to fail.
4. **Run `cargo fmt --all`, and then `cargo xtask verify --fast`.** A finding is one line, `[rule] path:line: what is wrong — fix: what to do`. `cargo xtask explain <rule>` says why the rule holds.
5. **Mend a finding by changing the code.** A suppression is for the one place that must do what a lint refuses, and it says why.

## Which reference to open

| You are about to | Open |
|---|---|
| write an `enum` or a `match`; model a state; add an id or an amount; take a `bool`; publish a set of values; read data from outside | [`types.md`](references/types.md) |
| write code that can fail; return a refusal; word a message or a fix; reach for `unwrap`, an index or `unsafe` | [`failure.md`](references/failure.md) |
| meet a lint's finding; silence a lint or a rule; add a lint; meet a size | [`lints-and-suppressions.md`](references/lints-and-suppressions.md) |
| write a `//!` or a `///`; add a public item; write a comment; take text from another project | [`documentation.md`](references/documentation.md) |
| print, or end the process | [`decide-apart-from-apply.md`](../../patterns/decide-apart-from-apply.md) |
| reach the clock, a file, a setting or an outside system | [`ports-as-one-value.md`](../../patterns/ports-as-one-value.md) |
| act on an outside system | [`look-before-you-act.md`](../../patterns/look-before-you-act.md) |
| write what the tree already does more than one way | [`the-file-to-copy.md`](../../patterns/the-file-to-copy.md) |

## The rules, each in one line

[`types.md`](references/types.md):

| Rule | Held by |
|---|---|
| A closed set of cases is an enum that is matched in full, with no arm and no `..` that takes whatever is left | SUM-001; review, for what it does not see |
| A choice between two is an enum too, never a `bool` parameter | NAME-005 |
| A machine is one value: each state is a case that carries what holds in it | review |
| An id is a type of its own, and so is a unit | review |
| A set that may grow says so where it is published, and "a published shape only grows" holds of every change that names the file in no [`Shape-Change` trailer](../writing-tests/references/changing-a-test.md#a-published-shape-that-narrows-says-why) | the test `the_schema_admits_what_a_newer_program_may_say`, for the sets that are published; OUT-003, for what is taken away, retyped or newly required: a field added to a published type is left out of `required`, as [`types.md`](references/types.md#a-set-that-may-grow-says-so) says how |
| Data from outside is read once, at the edge, into a type | review |
| An older stored shape is lifted to today's where it is read | review |
| No answer depends on order | `iter_over_hash_type`, for a `for` over a hash container; review, for a chain of calls over one |

[`failure.md`](references/failure.md):

| Rule | Held by |
|---|---|
| No panic that input can reach | LOG-009 (`unwrap_used`, `expect_used`, `panic`); `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `string_slice`, each for the forms that it names; review, for a suppression's reason and a panic that no lint names, as [`failure.md`](references/failure.md#no-panic-that-input-can-reach) says |
| A failure is told by its type, never by its words | review |
| A refusal is whole where it is made: its code, its sentence, its fix and what to run next | the types of `crates/wire`; the test `a_refusal_holds_its_error_and_its_fix` |
| The exit status and whether to retry follow from the code alone | the types of `crates/wire` |
| A message states a fact and a fix gives an instruction, each in full sentences | review |
| A tool that failed is told apart from a finding | the test `a_tool_that_could_not_judge_is_a_failed_tool` |
| Only `main` ends the process | `clippy/exit`, outside a `main`; review |
| No `unsafe` | `unsafe_code`, which the workspace forbids |

[`lints-and-suppressions.md`](references/lints-and-suppressions.md):

| Rule | Held by |
|---|---|
| The workspace's lints are set once, each is denied, and every crate takes them | LINTS-001 |
| A suppression is `#[expect(lint, reason = "…")]` on the one item: never an `allow`, never for a file or a module | LINTS-002 |
| A rule of ours is turned off for one rule on one line, under a comment that says why, in Rust and in a workflow's or a chart's YAML alone | LINTS-002 |
| A function holds at most 80 lines, a file 500, and a folder 15 files of code | `too_many_lines`, STRUCT-001, STRUCT-006 |
| A tool lays out every file | the check `rustfmt` |
| A rule or a lint enters with a fault that it must refuse | the tests `every_rule_names_what_holds_it_and_a_fault_that_it_refuses` and `every_lint_of_the_workspace_has_a_planted_fault` |

[`documentation.md`](references/documentation.md):

| Rule | Held by |
|---|---|
| Every file opens with its licence line, and then says what it is | `missing_crate_level_docs`, for a crate's root; review |
| Every public item is documented, and a private one too | `missing_docs`, for what a crate publishes; review |
| A doc comment's first line is one sentence, in the third person and the present tense | review |
| A function that can fail says when, under `# Errors`, and one that can panic under `# Panics` | `missing_errors_doc` and `missing_panics_doc`, for a public one |
| A link in a doc comment resolves | `broken_intra_doc_links`, `private_intra_doc_links`, `bare_urls`, `redundant_explicit_links`; review, for a private item of a library |
| An example in a doc comment runs | the check `examples` |
| A comment says why, and never what | review |
| Text that follows another project's names the project and the commit | review |

The families that one row each states here, every one a single rule but LOG, whose several rules `tools/xtask/rules.toml` lists:

| Rule | In Rust | Exemplar | Held by |
|---|---|---|---|
| **Nothing prints but the program's one output,** so that what it prints can be parsed | a function returns what it has to say, and `main` alone writes it | [`crates/hosts/firstorder/src/main.rs`](../../../crates/hosts/firstorder/src/main.rs) | OUT-001; `disallowed_methods`, for the two standard streams |
| **A log line says what happened in fields, through the one logger,** so that it can be searched and counted, and holds no free text | a macro of `tracing`, with a dotted `event`, ids and codes as fields, and a failure logged once, where it is handled | [`crates/hosts/firstorder/src/logging/engine.rs`](../../../crates/hosts/firstorder/src/logging/engine.rs) | the family LOG, each rule as `cargo xtask explain` says |
| **The clock is a value that the code is handed, and nothing sleeps,** so that a test ends the same way on every machine | take the time as a parameter; wait on an event | the list of [`clippy.toml`](../../../clippy.toml) | `disallowed_methods` |
| **Policy and settings are values that a caller passes,** never a global and never a default that the code reads for itself | a parameter, from the host down | | review |
| **A generated file is never edited by hand,** so that its source stays the one place to change | change the types of `crates/wire`, or its table of the endpoints, run `cargo xtask gen`, then `pnpm --dir typescript/firstorder run generate`, and commit what both write | [`contracts/describe.json`](../../../contracts/describe.json) | the check `gen` of `crates`, which runs `cargo xtask gen --check`, and that of `typescript`, for the client's files |
| **A clone of a shared pointer says so,** so that a cheap clone is told from a deep one | `Arc::clone(&x)`, never `x.clone()` | | `clone_on_ref_ptr` |

## Pointers

- The root [`Cargo.toml`](../../../Cargo.toml), `[workspace.lints]`: the workspace's lints, each with a comment that says why
- [`clippy.toml`](../../../clippy.toml): the thresholds, and the calls that are refused
- [`tools/xtask/rules.toml`](../../../tools/xtask/rules.toml): each rule of ours, with its reason, its fix, what holds it and what it does not see
- [`tools/AGENTS.md`](../../../tools/AGENTS.md): the hub of the tool that judges a change, with the words fault, finding and rule
- [`architecture`](../architecture/SKILL.md), where the code goes
- [`writing-tests`](../writing-tests/SKILL.md), how the code is tested
- [`REVIEW.md`](../../../REVIEW.md): what a review reports of a change
