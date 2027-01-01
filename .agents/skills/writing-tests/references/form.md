# The form of a test

Open this before you write a test's name, its three parts or its body, and before you state a value that it expects.

One test in full is `a_refusal_holds_its_error_and_its_fix`, in [`crates/wire/tests/wire/envelopes.rs`](../../../../crates/wire/tests/wire/envelopes.rs). Read it beside this file: its name is a sentence, its three parts stand above its attribute, and it expects one whole line, written out.

## Named for what holds

**A test is a free function, named for what holds and when,** so that the name of a failing test says what broke.

The name is a sentence in snake case: `a_refusal_holds_its_error_and_its_fix`, and never a name that says only which function is called. A name claims no more than its body shows: `each` and `every` are for a body that goes through every member. No type groups tests, and no test needs another to have run before it. A function that builds an input is a plain function beside the tests, with a `///` of its own. It may panic only in a file that the root names with `#[cfg(test)] mod`: [`kinds-and-places.md`](kinds-and-places.md#one-folder-of-tests).

Held by review.

## Three parts

**A test says its scenario in three parts, in this order: one sentence that says what holds, `Scenario:` with what is done, and `Expected behavior:` with a list,** so that a reader knows what a failure means before reading the body, and can tell a wrong test from wrong code.

```rust
/// <What holds, as one sentence in the present tense.>
///
/// Scenario: <what is given, and what is done>.
///
/// Expected behavior:
/// - <an outcome that the body asserts>;
/// - <the last outcome>.
#[test]
fn <what_holds_and_when>() {
```

- **The parts are the `///` lines directly above the test's attribute.** The two labels are written exactly so, the second with `behavior` and no `u`, and `Expected behavior:` stands alone on its line, with the list under it.
- **The first line says what the name says,** in words.
- **`Scenario:` says what is given and what is done,** and never the calls that do it. A test that goes through the members of a list says what the members are and where the list comes from. A test that plants a fault says what is planted.
- **`Expected behavior:` lists what a caller could observe,** one outcome to an item. Where the body asserts an exact value, the item says what the value holds.
- **The list and the body agree:** every outcome that is listed is asserted, and every assertion stands under an outcome that is listed.
- **No test is exempt:** not a short one, and not a test of the tool. An example in a doc comment is no test in this sense: its words are the comment that it stands in.

Held by TEST-005, for the three parts, their order and a list of at least one item. Whether the words are true, and whether the list and the body agree, is held by review; TEST-028 asks a model the same, as advice.

## It asserts

**Every test asserts something that the code could get wrong,** because a test that cannot fail holds nothing.

- **The assertion is in the body,** or in a helper that the body calls and whose name opens with `assert_` or `check_`, so that a reader of the body sees where the judgement is made. A port's `suite`, the tests that every implementation of the port passes, asserts for the test that calls it: [`ports-as-one-value.md`](../../../patterns/ports-as-one-value.md).
- **A test may panic, since its failure is the panic.** [`clippy.toml`](../../../../clippy.toml) admits `unwrap`, `expect`, `panic!` and an index in a `#[test]` function and under `#[cfg(test)]`, and nowhere else.
- **An assertion in a loop names its case,** as the last argument of the assertion, so that a failure says which member failed: `assert_eq!(output.status.code(), Some(2), "{words:?}");`. A loop over a list that may be empty asserts first that it is not.
- **A test asserts what a caller observes,** never a private field.

Held by TEST-017, a net for the test that asserts nothing; by `unreachable_code`, for an assertion that stands after a `return`; and by `assertions_on_constants`, for an `assert!` of a constant. An assertion that compares two constants, one that a branch passes by, and a helper that asserts nothing under such a name, are held by review.

## The exact value, and where it comes from

**A test names the exact value that it expects, and takes it from what states the behaviour, never from the code under test,** so that the test fails when the code and its statement differ.

- **Write the value out, whole:** the whole line, the whole finding, the whole list. A part lets the rest change in silence. The test that the head of this file names compares the entire line.
- **Take it from where the behaviour is stated:** a statement of a page of [`docs/spec/`](../../../../docs/spec/contexts.md), the doc comment of the item under test, a rule's own sentence in [`tools/xtask/rules.toml`](../../../../tools/xtask/rules.toml), or a file that the repository publishes, read with `include_str!`.
- **Never work the value out with the code under test,** and never paste what the code printed without reading it against its statement. A constant of the code under test is the code's own answer too: the test writes the text out.
- **Where nothing states the behaviour, state it first:** in the item's doc comment, or on a page where a reader relies on it. [`writing-the-specification`](../../writing-the-specification/SKILL.md) says how a statement enters a page.

One kind of test compares two copies of a fact, and its expected value is the other copy. [`the_answer_and_the_map_agree`](../../../../crates/wire/tests/wire/map.rs) holds the program's own list of rows and contexts to `crates/map.toml`, and [`the_committed_schema_is_what_the_type_says`](../../../../crates/wire/tests/wire/files.rs) holds a committed file to its source. Such a test says in its first line which two it compares, and stands beside a test that plants a difference and sees it found.

Held by review.

## Nothing of the machine

**A test names no file system, network, process or environment,** so that it ends the same way on every machine. What the code reads, it takes as a value or as a port, and the test gives it one of its own. `include_str!` reads a file of the repository when the test is compiled, and is no reading of the machine.

Two kinds of crate are what reaches the machine, so their tests may: a host, which is a program, and an `infrastructure` crate, which speaks to an outside system. The tests of a third reach a database's server: `utils/pg`, the crate of `utils` that the `infrastructure` crates share to reach a database, whose tests reach the server that `cargo xtask verify` starts through the crate's own helper, or a stand-in of the crate's own, and name nothing of the machine themselves.

Held by TEST-002, for the tests of `crates/`. It reads names and not what a call reaches: `cargo xtask explain TEST-002` says what it does not see.

**A test reads no clock and never sleeps.** The clock is a value that the test passes, and a wait is an event that the test gives: [`ports-as-one-value.md`](../../../patterns/ports-as-one-value.md).

Held by `disallowed_methods`, whose list is in [`clippy.toml`](../../../../clippy.toml).

## Inside its time

**A test runs for less than 4 seconds,** so that a slow test is found in the change that brings it. One that runs longer is ended, and is a finding. A test that repeats costly work does it once, and none waits on real time.

**A test whose claim sets how much it does may have a longer limit,** which the runner's settings give it by its name, with the reason. Read its body, and time nothing. Such a test goes over every member of what its name and its scenario claim, so that one member fewer would claim less, or over a few cases drawn of it, where it has more members than a test can go over; it sends ten commands, begins ten beats or has one beat take ten cards, or more, and does once what they share; and each step waits for an answer, never for a time. Where one of the three is untrue, this rule gives the test no longer limit, and it is mended at its cause: it waits on real time, does again what it could do once, or does little and is slow.

Held by TEST-027, through the setting of [`.config/nextest.toml`](../../../../.config/nextest.toml). The tests of the repository's own tool run the real tools, and that file gives them longer. It gives longer too to the tests of the program's own binary but the engine's, of which those that start a program wait on it, to those that start a real Postgres, each of which makes a cluster, to the two tests of the board's application that run two organisations' commands together and then each alone, each of which does many commands' work, and to the engine's tests that kill or freeze it at call after call of its beat and the one that advances as many failing cards as a beat takes, each of which does many beats' work. Whether a test that is given longer for what it claims has the three is held by review; `cargo xtask explain TEST-027` says what the rule then does not find.

## Seen to fail

**A test is seen to fail before it is trusted.** Write it before the code that makes it pass, or break that code in one line and run the test. For a fix, the test fails on the code as it was. [`planted-faults.md`](planted-faults.md) gives the breaks that a change owes before it is handed over.

Held by review.
