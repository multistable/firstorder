# The kinds of test, and where each stands

Open this before you write any test: it says which kind the behaviour needs, and where that kind stands.

## The kinds

| Kind | Where | What it is for | Exemplar |
|---|---|---|---|
| a crate's test | the crate's one folder of tests, `tests/<crate>/`, a file for each concept under its `main.rs` | one behaviour of the crate, through what the crate publishes | [`crates/wire/tests/wire/envelopes.rs`](../../../../crates/wire/tests/wire/envelopes.rs) |
| a host's test | the host's `tests/<crate>/`; a use case, or an order, over several contexts' stores, [a program of its own](#a-hosts-tests-run-the-built-program) | the built program as a caller meets it: what it prints, and the status that it exits with; or a use case, or an order, that holds over the stores of several contexts | [`crates/hosts/firstorder/tests/firstorder/main.rs`](../../../../crates/hosts/firstorder/tests/firstorder/main.rs) |
| an example | the `# Examples` of an item's doc comment | that the example which a reader copies runs | `Description::of`, in [`crates/wire/src/description.rs`](../../../../crates/wire/src/description.rs) |
| an example that must not compile | the doc comment of the item that it is about, beside its twin: an example that compiles, of the same names, which differs from it in the one thing that is refused | that code which a law forbids does not compile. Its mark names the error, as `compile_fail,E0308`, for a reader alone: the toolchain passes the example whatever stops it, so the twin is what fails when a name that both use is renamed | `PostgresStore::new`, in [`crates/contexts/access/infrastructure/src/store.rs`](../../../../crates/contexts/access/infrastructure/src/store.rs) |
| a census | the crate's folder of tests | every member of one list, held to what each member owes | [`crates/cli/cli/tests/cli/census.rs`](../../../../crates/cli/cli/tests/cli/census.rs) |
| a planted fault | beside the test that it proves | that a fault which was made on purpose is found | `a_planted_map_differs`, in [`crates/wire/tests/wire/map.rs`](../../../../crates/wire/tests/wire/map.rs) |
| a test of two copies | the folder of tests of the crate that holds the source | that a committed file, or a second list, says what its source says | [`crates/wire/tests/wire/files.rs`](../../../../crates/wire/tests/wire/files.rs) |

## One folder of tests

**A crate's tests stand in one folder, `tests/<crate>/`, which is one test program,** but for [two exceptions](#a-hosts-tests-run-the-built-program), because each program costs a link, and so that a reader finds a crate's tests in one place. Its `main.rs`, the root, opens with a `//!` that says what the program holds, and names each other file with `#[cfg(test)] mod`: a file for each concept.

The mark lets a function beside the tests panic as a test may: clippy admits a panic in a `#[test]` function and under `#[cfg(test)]`, and nowhere else. Under a plain `mod` line a helper that unwraps is refused. So is one in the root itself, which returns its failure, as the helpers of the host's tests do.

Exemplar: [`crates/cli/cli/tests/cli/main.rs`](../../../../crates/cli/cli/tests/cli/main.rs) names `census` so.

A folder of code has a size that it does not pass, so a folder of tests at that size groups its files in folders, each named for one area. [`coding-style`](../../coding-style/SKILL.md) gives the number.

Held by STRUCT-006, for the size; by `unwrap_used`, `expect_used`, `panic` and `indexing_slicing`, for a helper that panics outside the mark; and by review, for the one folder and for the mark.

## The mirror

**A file of tests is named for the concept that it holds, as the file of code is,** so that a change to the code finds its tests by a name, and a reader of a failing test finds the code. Most often the concept is one file of `src/`, and the file of tests carries its name. Where a behaviour runs through several files, the file of tests is named for the behaviour.

Exemplar: [`tools/xtask/tests/xtask/map.rs`](../../../../tools/xtask/tests/xtask/map.rs) holds [`tools/xtask/src/checks/map.rs`](../../../../tools/xtask/src/checks/map.rs), and `doctor.rs`, `secrets.rs` and `shape.rs` each hold the file of their name.

A test moves with its code: a concept that moves to another file takes its tests to the file of that name, in the same change. TEST-016 reads a test that only moved as the same test.

Held by review.

## Through what a caller calls

**A test asks its crate as a caller does: through what the crate publishes, or by running the program,** so that what is private can change, and the test still says what the crate does.

A test that can only be written against a private part stands beside that part, inside `src/`, under `#[cfg(test)]`. It is the exception, and it says in its first line what no caller could show. TEST-002 reads a test there as it reads one of `tests/`.

Held by review.

## A host's tests run the built program

**A host is a crate that is a program. Its tests run the built program, and hold what only a process shows, or a use case, or an order, that holds over the stores of several contexts.** What only a process shows: the lines that reach standard output, each for what it is, a saying or the answer, and that nothing reaches standard error; the exit status, and what happens when the reader of the output goes away. What a command answers is held by the tests of the crate that answers.

Exemplar: `a_closed_output_ends_the_program_quietly` runs the program with an output whose reader is closed already.

Six kinds of test stand in a host's tests and run no program of ours. The first is a use case, or an order, that holds over the stores of several contexts. A test of an `application` may take its own context's store alone, as `tests_may_import` of [`crates/map.toml`](../../../../crates/map.toml) says, and a host may name them all. Such tests stand in a test program of their own, `tests/<their name>/`, one of the two exceptions to one program a crate, so that the runner's allowance for a started program names the program's own tests alone; its root says so in its first line, and so does their context's hub.

Exemplar: [`engine.rs`](../../../../crates/hosts/firstorder/tests/engine/engine.rs) holds the engine's use cases, which run over the board's store and the flow's.

The second is a transport's, over a socket of the test's own, since a row below the hosts may open none: [`http.rs`](../../../../crates/hosts/firstorder/tests/firstorder/cards/http.rs) holds the client's transport against listeners that answer as each test writes.

The third is of what a context's router mounts, which a host alone may make over the stores that the program gives it: [`mounted.rs`](../../../../crates/hosts/firstorder/tests/firstorder/endpoints/mounted.rs) holds the board's router to the table of the endpoints. The router that `serve` puts together is private to the program, so its test stands beside it: [`src/serve/tests/mounted.rs`](../../../../crates/hosts/firstorder/src/serve/tests/mounted.rs).

The fourth is of a stand-in of a lower row, held to the context whose rules it repeats, since a host alone may import both: [`attempts/mod.rs`](../../../../crates/hosts/firstorder/tests/firstorder/attempts/mod.rs) holds the program that stands in for ours in a runner's tests to flow's table of an attempt.

The fifth starts a real Postgres on the machine. Such tests have a test program of their own too, [`tests/postgres/`](../../../../crates/hosts/firstorder/tests/postgres/main.rs), the other exception, since they run what somebody else compiled, and so only where they are asked for: whatever runs one, it fails where `FIRSTORDER_TEST_POSTGRES_SERVER` is not `yes`.

The sixth is of one context's table held to another context's rule, since a context's domain reaches no other's and a host alone may import both: [`asked/mod.rs`](../../../../crates/hosts/firstorder/tests/firstorder/asked/mod.rs) holds access's check of a permission to the board's table of what each command asks, which it reads by its path.

Held by review.

## A census

A census is a test that reads every member of one list and holds each to what every member owes, so that a member is held from the change that lists it, and nobody writes its test again.

- **It reads the list itself,** never a copy of it: the census of commands reads `COMMANDS`, the list that the program answers from.
- **It says each fault as a sentence,** and returns the faults as values, so that a second test can plant an answer with one fault and see that sentence, and no other: [`planted-faults.md`](planted-faults.md).

[`writing-clis`](../../writing-clis/SKILL.md) says what the census of commands holds.

## What runs them

`cargo xtask verify` runs the checks that [`members.toml`](../../../../members.toml) lists. Five of them run the tests of the Rust workspace: `test` of the member `crates`, which runs every test but those of the next three; `server` of the same member, which runs those that start a real Postgres, where `FIRSTORDER_TEST_POSTGRES_SERVER` is `yes`, and says where it is not that they did not run; `test` of the member `tools`, which runs the tool's own but those of the next; `cases` of the member `terraform`, which runs the tool's own of the checks of the Terraform modules; and `examples`, which runs every example of a doc comment. A run that owes the tool's tests runs `test` of `tools` and `cases`. `--fast` leaves out every check that runs tests. A test that fails is a finding named `test`, at the line where it failed.

Four more checks read the tests and run none: `rules`, which holds TEST-002, TEST-005, TEST-017 and the skipped test of TEST-016; `clippy`, which holds the lints; `shape`, which holds TEST-030; and `weakened`, which compares each test with what it was where the change left `main`.
