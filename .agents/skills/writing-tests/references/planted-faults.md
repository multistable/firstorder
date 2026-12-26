# Planted faults

A test that passes shows that the code and the test agree. It does not show that the test would fail if the code went wrong. A planted fault does: a fault is made on purpose, and the rule or the test that should refuse it is seen to. Open this when you add a rule, a lint, a census, a member of a list or a bound, and before you hand a change over.

## A rule enters with a fault that it must refuse

**A rule of ours, but for a [judged one](../../../../tools/AGENTS.md), and a lint that the root `Cargo.toml` switches on, enters with a planted fault: a small piece of code that breaks the rule, which the rule is seen to refuse,** so that a rule which is loosened or dropped fails a test.

- **A fault names the rule that must refuse it.** A file of `tools/xtask/planted/rust/` holds one fault, in the folder of its rule, or says that it holds none. A crate of `tools/xtask/planted/crates/`, for a rule that one file cannot break, holds several, each under a comment that names its rule, or the two rules that refuse it. The test runs every check over every planted fault, and holds that the findings are the planted ones, each by the rule that is named, at its own line, and nothing else. A finding that no fault names fails it, so no rule refuses a fault in another's place unseen.
- **The rule's entry names its fault.** In [`tools/xtask/rules.toml`](../../../../tools/xtask/rules.toml), `case` is a folder of `tools/xtask/planted/` or a test, as `<file>::<test>`; a judged rule's is the folder of its cases, under `tools/semantic/`.

The first lines of [`tools/xtask/tests/xtask/planted.rs`](../../../../tools/xtask/tests/xtask/planted.rs) say where a planted file stands and how it marks its fault.

Held by three tests of the tool: `every_rule_names_what_holds_it_and_a_fault_that_it_refuses`, `every_lint_of_the_workspace_has_a_planted_fault` and `each_planted_fault_is_refused_by_its_own_rule_alone`. The second lists the few settings that have no fault of their own, each with its reason: a group of lints, and a lint whose fault another refuses at the same line. A planted fault that a change deletes is a finding of TEST-016, until a commit says why.

## A function that finds faults: a control, and a plant for each fault

**A function that finds faults, as a census has, enters with an input that it passes, the control, and with a planted input for each fault that it can say,** so that every fault it can say has been seen to be said, and none is said of what is right.

Each place where the function adds a fault is a branch, and a branch with no plant may never fire without anyone knowing.

1. Write the function so that it returns its faults as values, each a sentence.
2. Hold that it finds nothing in an input that is right.
3. For each branch, change one thing of the right input, and hold the one sentence that the change gives, and no other.
4. Count the branches against the plants.

Exemplar: `faults`, in [`crates/cli/cli/tests/cli/census.rs`](../../../../crates/cli/cli/tests/cli/census.rs), says a sentence for each rule that an answer breaks. `a_planted_answer_is_refused` plants a good answer and a good refusal with one fault at a time, once for each sentence, and holds that each is refused for its own fault alone. `each_command_answers_as_every_command_must` is the control.

Held by review.

## A list member by member, a bound on both sides

**A list is tested member by member, and a bound on both its sides,** so that a member which is dropped, or a bound which moves by one, fails a test.

- **A list:** the test goes through every member and says what is expected of each. A test of the first member alone passes when the last is deleted.
- **A bound:** the test covers the largest value that passes and the smallest that is refused. A test of a value in the middle passes when the bound moves.
- **A closed set of cases:** a `match` in the test names every case, so that a case which is added stops the build until the test says what is expected of it.

Exemplar: `a_planted_map_differs`, in [`crates/wire/tests/wire/map.rs`](../../../../crates/wire/tests/wire/map.rs), plants four faults, and each is found in its own list and in no other.

Held by review.

## A named test is opened

**A statement that names the test which holds it is confirmed by opening the test,** so that no page, no folder's `AGENTS.md` and no skill promises what nothing holds.

When you write "held by" and a test's name, open the test and ask one question: if the statement were made false in the code, would this test fail? A test that only calls the same function is not enough. If the answer is no, write the test, or say that review holds the statement.

The same holds when you change a test that a statement names: read the statement, and keep the test holding it.

Held by review.

## Before a change is handed over

**Each judgement that a change adds is broken on purpose, and a test that can be named fails,** so that the change's own tests are known to hold it.

A judgement is a branch that refuses, a bound, a case of a `match`, a member of a list, a place in an order. For each one that the change adds:

1. Break it with a change of one line: turn the condition over, move the bound by one, drop the member.
2. Run the tests of the crate. A test fails, and its name says what broke.
3. Put the line back.

Where the break fails no test, nothing holds the judgement: write its test. The pull request says, for each judgement, which line was broken and which test failed, so that a reader can do it again.

Held by review.
