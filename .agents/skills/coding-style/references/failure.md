# Failure

How code fails here: what never panics, how a failure is typed, what a refusal holds, and how a message is worded. Open this before you write code that can fail, return a refusal, word a message or a fix, or reach for `unwrap`, an index or `unsafe`.

## No panic that input can reach

**No input reaches a panic,** so that no input ends the program with a panic's log line where an answer was owed. Outside a test the lints below refuse the forms that they name: each `unwrap`, `expect`, `panic!`, index and slice of a text, and each `todo!`, `unimplemented!` and `unreachable!`. One of these that no input can reach, such as a constant that a test reads, stands under a suppression in its [one form](lints-and-suppressions.md#a-suppression-in-its-one-form), whose reason names what holds it. A panic that no lint names, such as an `assert!` or a call that panics out of range, as `Vec::remove` does, is review's.

In Rust:

- No `unwrap` and no `expect`: return the failure with `?`, or match it.
- No `panic!`, and no index: use `get`, a pattern, or an iterator.
- No `todo!`, `unimplemented!` or `unreachable!`, and no slice of a text by position. A case that cannot happen is a case that the type should not have: [`types.md`](types.md).

A test may `unwrap`, `expect`, `panic!` and index, since its failure is the panic: [`clippy.toml`](../../../../clippy.toml) says so. What the third point refuses is refused in a test too.

Held by LOG-009, whose findings carry `unwrap_used`, `expect_used` and `panic`; by `todo`, `unimplemented`, `unreachable`, `indexing_slicing` and `string_slice`; and by review, for a suppression's reason and for a panic that no lint names.

## A failure is told by its type

**A caller does something else for each kind of failure without reading a message,** so that a change of wording changes no behaviour.

In Rust, in a crate of the program:

- A function whose failures a caller tells apart returns a `Result` whose error is an enum or a struct of its crate, with a case for each thing that the caller does otherwise. Never a text.
- Two places need no type of their own. A function that fails only where its writer does returns the writer's `std::io::Result`, as `run` does in [`crates/cli/cli/src/answers.rs`](../../../../crates/cli/cli/src/answers.rs). A `main` that only reports its failure may return a boxed error, as the generator of the schemas does in [`crates/wire/examples/schemas.rs`](../../../../crates/wire/examples/schemas.rs).
- Whether a failure is worth trying again is said by its type, where the failure is made. No list elsewhere names failures by their words.
- A library's error is read into the crate's own, in the adapter that calls the library. A library's type does not travel up.
- A case is named for the condition, never for the function that met it.

The repository's own tool is held less strictly: a reader there may return a text, since its one caller prints it.

Held by review.

## A refusal is whole where it is made

**A refusal that a caller acts on is data: its code, its sentence, its fix, and what can be run next,** all set where the refusal is made, so that nothing on the way to the caller adds to it, drops from it, or turns its type into text.

On main, in `crates/wire`:

- `Refusal::new` takes the code and the sentence, and sets whether to retry from the code. No caller says it apart.
- `Envelope::refused` takes the refusal, its fix, and the commands that can be run next.
- `Code::exit` gives the status that the program exits with. The writer of the answer chooses nothing.

So the exit status and whether to retry are each one fact, kept in one place: the code. A table elsewhere that maps a refusal to a status, a sentence or a fix is a second copy, and it drifts.

A code is added in [`crates/wire/src/refusal/code.rs`](../../../../crates/wire/src/refusal/code.rs), with its sentence, its status and whether it is worth trying again, and the schema is written again from the type.

Exemplar: `unnamed` and `misread`, in [`crates/cli/cli/src/answers.rs`](../../../../crates/cli/cli/src/answers.rs).

Held by the types of `crates/wire`, and by the tests `a_refusal_holds_its_error_and_its_fix` and `another_line_is_refused_with_what_to_run`.

## A message states a fact, and a fix gives an instruction

**The message says what is wrong, and the fix says what to do. Neither says the other again.**

- Each is full sentences: a capital first, a full stop last.
- An identifier, a path, a command and a value stand in backticks.
- What varies is named exactly: the file, the line, the value that was given and the one that was expected. Never "an error occurred".
- A fix is something that the reader can do now: a command to run, a line to change. Where nothing can be done, the message says who can.
- A message holds no secret, and no content of a file that may hold one.

Exemplar: the two texts of the refusal in [`crates/cli/cli/src/answers.rs`](../../../../crates/cli/cli/src/answers.rs); each `fix` of [`tools/xtask/rules.toml`](../../../../tools/xtask/rules.toml).

Held by review. For a finding of the tool, `sentence` in [`tools/xtask/src/finding.rs`](../../../../tools/xtask/src/finding.rs) makes each text full sentences on one line.

## A tool that failed is no finding, and no pass

**What could not judge says so, apart from what judged and found a fault,** so that a broken tool is never read as clean code, and never as a fault of the code.

Exemplar: in [`tools/xtask/src/finding.rs`](../../../../tools/xtask/src/finding.rs), `Finding` is a fault of the tree and `Failure` a tool that could not do its work. `cargo xtask verify` exits 2 where a tool failed, beside any finding, since what it did not judge is judged by nobody; 1 where there is a finding and no tool failed.

The same holds for any judgement that the program makes: "could not tell" is a case of its own, never folded into yes or into no.

Held by the test `a_tool_that_could_not_judge_is_a_failed_tool`, for the tool. Elsewhere, by review.

## Only `main` ends the process

A function returns its status, and `main` returns it to the system. Nothing calls `exit`.

Held by `clippy/exit`, outside a `main`. Inside one the lint passes a call, and review holds it.

## No `unsafe`

The workspace forbids `unsafe`, and a forbidden lint cannot be lifted in place.

Held by `unsafe_code`.
