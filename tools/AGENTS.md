The repository's own tools: `xtask`, which judges a change, and `hooks`, which run it before a push and in a coding session.

No part of the program: `xtask` is a crate of the Cargo workspace that stands outside the rows. The lints of the member `crates` run over the whole workspace, so they judge it too, and a change to it owes every check.

## Rules

- **What a change owes is listed as data:** a check is an entry of [`members.toml`](../members.toml), a rule of ours an entry of [`xtask/rules.toml`](xtask/rules.toml), a tool that the checks run an entry of [`xtask/tools.toml`](xtask/tools.toml) for each machine, and a held path an entry of [`xtask/door.toml`](xtask/door.toml), so that a person can read each list. Each is added in one place, except a held path, which `.github/CODEOWNERS` repeats for GitHub: the test `the_code_owners_are_the_held_paths` holds the two lists equal. Held by review.
- **A rule of ours enters with a planted fault that it must refuse,** so that a rule which is loosened or dropped fails a test: [`planted-faults.md`](../.agents/skills/writing-tests/references/planted-faults.md). Held by the tests `every_rule_names_what_holds_it_and_a_fault_that_it_refuses` and `each_planted_fault_is_refused_by_its_own_rule_alone`. A judged rule enters with cases of both labels in its place, held by the test `each_judged_rule_has_cases_of_both_labels_for_each_scope`.
- **A tool that the checks run is held to one version and to the hash of its bytes, and of its whole folder where its row gives a `tree`, and the copy in use is that one,** which `cargo xtask doctor --install` puts in the checkout's own build folder, so that a laptop and CI run the same tools. Held by PIN-001; PIN-002 holds an image whose container `verify` starts to its version and the digest of its index.
- **Before any test of the member `crates` is timed, `verify` runs once each program of the workspace that the tests start,** so that a test's limit judges the test and not a system's check of a newly built program on its first run. In one run of `verify`, every test begins once the checks that run none have ended, and those of `tools` after those of `crates`, as [`members.toml`](../members.toml) says. `cargo xtask explain TEST-027` says what it does not see. The test `the_programs_run_before_the_tests` holds that they run before the tests, and `each_program_that_the_listing_names_runs_once` that each runs once, with no words and no input.
- **A check that no machine runs unasked names a variable, by its key `asks` in [`members.toml`](../members.toml), and a run in which that is not `yes` leaves the check out and says so,** so that a check that did not run never passes in silence; such a run does not say which entry of `known.toml` covers less than it says. CI sets the variable. Held by the tests of [`verify/asks.rs`](xtask/tests/xtask/verify/asks.rs); that CI sets it, by review.
- **`ui/tools/render.ts` counts an entry of `known.toml` whose rule opens with `render/`,** since no check starts a browser; `verify` asks for its trailer. Held by `an_entry_of_the_render_s_is_left_to_the_render`.
- **No Rust code of the repository starts a shell outside its tests,** so that a branch's name, a title or a path, which whoever opens a pull request chooses, is an argument and never a script. The tool's one wait inside a container is let through at its line. Held by SEC-001, and `cargo xtask explain SEC-001` says what it does not see.
- **A tool that could not judge is no finding:** it is told apart, and a run with no finding exits 2 for it, so that a tool that broke never reads as code that is clean. Held by the test `a_tool_that_could_not_judge_is_a_failed_tool`.
- **The tool plans what a run of CI owes, and judges the run,** so that a change cannot narrow what it is judged by, and `ci-ok`, the last job of `.github/workflows/ci.yml`, answers for the whole run. `cargo xtask explain CI-001` says what a pull request owes, and what the rule does not see. Held by CI-001; CI-002 and SEC-003 hold each workflow to its hardening, CI-003 the rules that guard `main` to `.github/rules.toml`, and CI-004 the one secret to the one step that asks a model.
- **A pull request lands by `cargo xtask land`, which judges it from `main` as GitHub has it and merges it at the head that it judged,** so that what reaches `main` is the head that was judged, by `main`'s tool and never by the change's own. It counts two records for a change to a file of a held path, by either of the file's names: [`REVIEW.md`](../REVIEW.md) says what a record is, and which head it counts for. Held by LAND-001, and `cargo xtask explain LAND-001` says what it does not see.
- **Nothing of `crates/` imports a tool,** so that the program carries nothing of what judges it. Held by MAP-001.
- **Git runs `hooks/pre-push` before each push, which runs the checks that run no test, and a coding session that is started here answers to `hooks/session`,** so that a fault that needs no test is found before it is pushed, and the tests run in CI: [`CONTRIBUTING.md`](../CONTRIBUTING.md) says what each does, and `cargo xtask explain HOOK-001` what neither sees. Held by HOOK-001, once `cargo xtask doctor --install` has set git's hook.

## Map

<!-- begin generated map -->
- [`xtask/`](xtask/): the repository's own tool, run by `cargo xtask` and the name of one of its commands; `cargo xtask` alone lists them.
<!-- end generated map -->
- [`xtask/ORIGIN.md`](xtask/ORIGIN.md): where the tool comes from.
- [`xtask/rules.toml`](xtask/rules.toml): each rule of ours, by its id. `xtask/rules/` and `xtask/patterns/` hold what ast-grep reads for those that read code, and `xtask/planted/` the planted faults. `explain` reads a design rule from the design system's index, `ui/design-system/design-rules.md`.
- [`semantic/`](semantic/TEST-028/cases.toml): the cases of each judged rule, plain files that nothing builds.
- [`xtask/src/reports.rs`](xtask/src/reports.rs): how the report of each tool is read, Rust's, TypeScript's, Python's, the charts' and the modules', the `report` of a check.
- [`hooks/`](hooks/pre-push): `pre-push`, which git runs before a push, and `session`, which answers the hooks that `.claude/settings.json` names.

## Language

Owns:

- **fault**: one thing wrong with the tree: where it is, the rule that it breaks, and what is wrong.
- **finding**: one fault as it is reported, with what to do about it. The tool prints each as one line; a review writes one as [`REVIEW.md`](../REVIEW.md) says.
- **rule**: what must hold of the tree, with its reason and what holds it. A finding names the one that is broken: a rule of ours by its id, as `MAP-001`, which `xtask/rules.toml` states; another tool's by that tool's name for it, as `clippy/unwrap_used`; or a check's own name.
- **planted fault**: a fault that is made on purpose, in `xtask/planted/` or in a test, which its rule must refuse.
- **judged rule**: a rule of ours whose entry states `judged`, for a model to be asked through perch, as advice: it gates nothing.
- **scope (of a judged rule)**: one table of `judged`, its `each`, `where`, `sees` and `context`, which perch asks as one rule. Access's scope is another thing.
- **report (of a judged rule)**: what perch says of one unit, a test, a method or a file, with its probability: a lead, and no finding until a reader confirms it. The `report` of a check, which is how what a tool prints is read, is another thing.
- **case (of a judged rule)**: a unit under `semantic/<ID>/`, labelled `reported` or `holds` in that folder's `cases.toml`, with `from` and `why`, and the `page` that it was labelled by where its scope shows one. The command line's case is another thing, and so is the key `case` of any other rule's entry, which names its planted fault.
- **held path**: a file or a folder that `xtask/door.toml` lists: what judges a change, the page of the contexts and the licences.
- **remainder (of a head)**: what a head holds beyond git's own merge of a commit that was read with `main`: how its tree differs from that merge, and the messages of its commits that neither holds. What a reader of that commit has not read of the head.
- **plan (of a run of CI)**: what `cargo xtask ci plan --event <event>` answers of what a change owes: the jobs that the run owes, and whether it owes every check, or the checks that run no test with the tests of some members and crates, a line each; the planner is that command, run from the base's tree or the head's. Another sense than board's plan, a project's, which [`board.md`](../docs/spec/board.md) states.

Reads from [`members.toml`](../members.toml): check, the key by which that file names a command that a change to a member owes. A check on a card is board's, and another thing. From [`ui/AGENTS.md`](../ui/AGENTS.md): design rule, a rule of the design system, `DS-<AREA>-<NNN>`.

Never says: lane; ledger.

## Commands

```sh
cargo xtask  # lists every command of the tool
cargo xtask explain  # lists the rules; with an id, says what one holds, why, and what to do
cargo xtask doctor  # says what the checkout lacks, and changes nothing
cargo xtask land <number> --check  # says whether a pull request would land, and what it still owes; merges nothing
cargo xtask ci owed --between <base> <head>  # says what a change owes beside the checks that run no test: the members, and the crates that it reaches; a pull request's plan reads it
cargo xtask verify --tests --member crates --crates "<crates>"  # nextest's tests of these crates alone, and the examples, the queries and the programs whole; one word, which a shell quotes; the tool's own are refused: `--member "tools terraform"` runs them
cargo xtask remainder <read> <head>  # prints the remainder of the head beside the commit <read>, as REVIEW.md says
cargo test --package xtask  # the tool's own tests
```

## Pointers

- [`lints-and-suppressions.md`](../.agents/skills/coding-style/references/lints-and-suppressions.md#reading-a-finding), how a finding is read, and what to do about one
- [`changing-a-test.md`](../.agents/skills/writing-tests/references/changing-a-test.md), the list of known findings, and the trailers that a commit ends with
