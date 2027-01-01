---
name: writing-tests
description: "How a test is written here: the kinds of test and where each stands, the three parts that every test says, where an expected value comes from, what a test may reach and how long it may run, how a rule is shown to refuse a planted fault, and what a change owes when a test goes or asserts less. Use when you plan or write a test, change code that a test holds, add a rule, a lint or a check, or when `cargo xtask verify` prints TEST-002, TEST-005, TEST-016, TEST-017, TEST-027, TEST-030 or `test`."
---

# Writing tests

How a test is written here, and how it is shown to fail when the code is wrong. This file is an index: what to do before you write a test, which reference to open, and each rule in one line with what holds it.

A test is code: [`coding-style`](../coding-style/SKILL.md) holds for it, but for the panics that a test may make.

## Before you write a test

1. **Say what the test holds, as one sentence.** That sentence is its first line, and in short its name.
2. **Choose its kind and its place,** from [`kinds-and-places.md`](references/kinds-and-places.md).
3. **Take each expected value from what states the behaviour,** never from a run of the code under test, and write it out in the test: [`form.md`](references/form.md#the-exact-value-and-where-it-comes-from). A behaviour that nothing states is stated first: in its item's doc comment, or on a page, as [`writing-the-specification`](../writing-the-specification/SKILL.md) says.
4. **Write the three parts before the body:** the sentence, `Scenario:`, and `Expected behavior:` with one item for each outcome that the body will assert.
5. **See the test fail,** before the code that makes it pass exists, or with that code broken in one line. A test that was never seen to fail has shown nothing.
6. **Break what you added.** For each branch, bound and member of a list that the change judges, break the code in one line and see a test fail that you can name: [`planted-faults.md`](references/planted-faults.md).
7. **Run `cargo xtask verify`,** whole: `--fast` leaves out the checks that run tests.

## Which reference to open

| You are about to | Open |
|---|---|
| write any test; choose where it stands; write a census, a test that holds every member of one list; meet TEST-030 | [`kinds-and-places.md`](references/kinds-and-places.md) |
| write a test's name, its three parts or its body; state an expected value; meet TEST-002, TEST-005, TEST-017 or TEST-027 | [`form.md`](references/form.md) |
| add a rule, a lint, a census, a member of a list or a bound; hand a change over | [`planted-faults.md`](references/planted-faults.md) |
| change, rename, move or remove a test; meet TEST-016 or KNOWN-001; believe that a failing test is wrong | [`changing-a-test.md`](references/changing-a-test.md) |
| give a test something that stands for the clock or for an outside system | [`ports-as-one-value.md`](../../patterns/ports-as-one-value.md) |

## The rules, each in one line

[`kinds-and-places.md`](references/kinds-and-places.md):

| Rule | Held by |
|---|---|
| A crate's tests stand in one folder, `tests/<crate>/`, which is one test program, but for [two exceptions](references/kinds-and-places.md#a-hosts-tests-run-the-built-program) | review |
| The root of a crate's tests names each other file with `#[cfg(test)] mod`, so that a helper there may panic as a test may | `unwrap_used` and the lints beside it, for a helper that panics outside the mark; review |
| A file of tests is named for the concept that it holds, as the file of code is | review |
| A test asks its crate as a caller does: through what the crate publishes, or by running the program | review |
| A host's tests run the built program, and hold what only a process shows, or a use case, or an order, that holds over the stores of several contexts | review |
| An example in a doc comment runs | the check `examples` |
| An example that must not compile stands beside its twin, which compiles, in one doc comment | TEST-030; review, for whether the twin is of the same names and one difference away |

[`form.md`](references/form.md):

| Rule | Held by |
|---|---|
| A test is a free function, named for what holds and when | review |
| A test says its scenario in three parts: what holds, `Scenario:`, and `Expected behavior:` with a list | TEST-005, for the three parts; review, for whether the list and the body agree |
| Every test asserts something that the code could get wrong | TEST-017, a net for the empty test; `unreachable_code`; `assertions_on_constants`, for an `assert!` of a constant; review |
| A test names the exact value that it expects, and takes it from what states the behaviour, never from the code under test | review |
| A test names no file system, network, process or environment, but for those of a host and of an `infrastructure` crate; those of `utils/pg` reach the server that `verify` starts, through its own helper, or a stand-in of its own | TEST-002 |
| A test reads no clock and never sleeps | `disallowed_methods` |
| A test runs for less than 4 seconds | TEST-027 |
| A test whose claim sets how much it does may have a longer limit, by its name and with the reason | review |
| A test is seen to fail before it is trusted | review |

[`planted-faults.md`](references/planted-faults.md):

| Rule | Held by |
|---|---|
| A rule of ours, but for a [judged one](../../../tools/AGENTS.md), and a lint that the root `Cargo.toml` switches on, enters with a planted fault that it is seen to refuse | the tests `every_rule_names_what_holds_it_and_a_fault_that_it_refuses`, `every_lint_of_the_workspace_has_a_planted_fault` and `each_planted_fault_is_refused_by_its_own_rule_alone` |
| A function that finds faults enters with an input that it passes, and with a planted input for each fault that it can say | review |
| A list is tested member by member, and a bound on both its sides | review |
| A statement that names the test which holds it is confirmed by opening the test | review |
| Each judgement that a change adds is broken on purpose, and a test that can be named fails | review |

[`changing-a-test.md`](references/changing-a-test.md):

| Rule | Held by |
|---|---|
| A failing test is mended at its cause, and never changed so that it passes | review |
| A test that conflicts with what a page states is reported, and that part of the work stops there | review |
| No test is marked to be passed over | TEST-016; review, for a suppression of it |
| A test that a change removes, or that asserts less, is named in a commit of the change, with the reason | TEST-016, a net; review, for what it does not see |
| A finding is mended, and one that is let stand is listed with a reason, in a list that only shrinks and holds no finding of a test | KNOWN-001; review, for what the list is never for |
| A generated file is never edited so that a test passes | the check `gen`; OUT-003 |

## Running tests

```sh
cargo xtask verify  # every check that members.toml lists, the tests among them, but one that asks first
cargo xtask verify --member crates  # the checks of the Rust workspace, with the tests of every crate but the tool
cargo xtask verify --tests --member tools  # the tool's own tests, but those of the Terraform modules' checks, which `--member terraform` runs
cargo test --package firstorder-wire the_answer_and_the_map_agree  # the tests of one crate whose names hold a word
cargo test --doc --package firstorder-wire  # one crate's examples
cargo xtask tests  # each test that the change removes or loosens, unless a commit says why
cargo xtask explain TEST-016  # what a rule holds, why, and what it does not see
```

## Pointers

- [`tools/xtask/rules.toml`](../../../tools/xtask/rules.toml): each rule of ours, with its reason, its fix, the planted fault that it refuses, or its cases, and what it does not see
- [`.config/nextest.toml`](../../../.config/nextest.toml): how the tests run, and how long one may
- [`clippy.toml`](../../../clippy.toml): what a test may do that other code may not, and the calls that are refused
- [`CONTRIBUTING.md`](../../../CONTRIBUTING.md): the trailers that a commit may end with
- [`architecture`](../architecture/SKILL.md), [`inside-a-crate.md`](../architecture/references/inside-a-crate.md): how a crate is laid out
- [`writing-clis`](../writing-clis/SKILL.md): what the census of commands holds
- [`tools/AGENTS.md`](../../../tools/AGENTS.md): the hub of the tool that judges a change, with the words fault, finding, rule and planted fault
- [`REVIEW.md`](../../../REVIEW.md): what a review reports of a change: among the rest, a test that cannot fail, and an expected value that moved with the code
