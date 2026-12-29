# Changing a test

A test that exists is a statement that someone relied on. Open this before you change, rename, move or remove a test, when a test fails and you believe that the test is wrong, and when `cargo xtask verify` prints TEST-016, KNOWN-001 or OUT-003.

## First ask which is wrong

**A failing test is mended at its cause:** make the code do what the test expects, or change the test where what it expects is wrong, and say in the pull request which it was. Most often it is the code.

A test is wrong when what it expects is no longer what is stated: by a page of [`docs/spec/`](../../../../docs/spec/contexts.md), by a rule, or by the hub, the `AGENTS.md`, of its crate's folder. Then the statement and the test change together, in a change that says why. A test is never changed so that it passes.

Held by review.

## A test and its statement disagree

**A test that conflicts with what a page states is reported, and that part of the work stops there.**

When a test that you must pass asks for what its page does not say, or a page and the code say two things and the difference is not your change, mend neither in passing. Report it: which test, which statement of which page, and what each says. The page is what a reader was promised, so the code is mended to it unless the page is wrong, and a wrong page changes with its tests, in a change that says so: [`writing-the-specification`](../../writing-the-specification/SKILL.md).

Held by review.

## No test is skipped

**No test is marked to be passed over:** not with `#[ignore]`, not with a `cfg_attr` that gives it, and not under `#[cfg(any())]`, the condition that holds nowhere, on the test, on its module or at the head of its file. A skipped test holds nothing while it still reads as held. Make it pass, or delete it in the open, as the next section says: its trailer admits a removal, and never a skipped test.

A test that can run on one platform alone is compiled there alone, by a `#[cfg]` that names the platform.

A suppression of TEST-016, with its reason, would silence a skipped test, and nothing refuses one: it is never written.

Held by TEST-016, in the check `rules`; by review, for a suppression of it.

## A test that goes, or asserts less, says why

**A test that a change removes, or that asserts less than it did, is named in a commit of the change, with the reason,** so that nothing stops being held in silence.

The commit's message ends with a trailer:

```text
Test-Change: <path>::<test> <reason>
```

`<path>` is the test's file from the repository's root, `<test>` the function's name, and the reason a sentence. The finding's fix prints the line with the path and the name filled in. A trailer with no reason admits nothing. Any commit of the change may carry it, and one trailer answers for one test.

`cargo xtask tests` compares each test of the files that the change touches with what it was where the change left `main`: first with the tests of its name in its own file, where the file holds as many of them as it did, and then, for what is left on each side, by the test's name across files. It finds:

| The change | What it is |
|---|---|
| a test's name is gone | a removal. A rename is one too: its trailer names the old name, and its reason says the new one |
| a test leaves its file and stands in another, under its name | the same test, and no finding |
| a new test whose name a test of another file holds | a new test, and no finding, where each file that held a test of its name holds as many of them as it did. Where one of them moves to another file in the same change, or its file is renamed, the new test is counted with the moved one, and the check finds the moved one changed |
| a test holds fewer assertions | a loosened test. An assertion is what TEST-017 reads as one: [`form.md`](form.md#it-asserts) |
| a test's attributes change, its doc apart, or its module gains one | an attribute can skip a test, or let it pass, as `#[should_panic]` does |
| a planted fault is deleted | a rule that is no longer shown to refuse. Its trailer names the file alone |

It judges the change against `origin/main` as this clone last fetched it: run `git fetch origin` first. Where the clone has no `origin/main`, the check exits 2 and says so. Work that is not committed is judged too.

**The check is a net, and no guard.** A test that asserts as often and asks for less passes it. So does an assertion that a branch now passes by, and one that is made weaker in place, as an exact value that becomes a range. `cargo xtask explain TEST-016` says all that it does not see. What it does not see is held by review: the reader of a change reads every test that the change touches, and asks of each expected value that moved what stated the new one; but the lines that a script wrote are read as [`REVIEW.md`](../../../../REVIEW.md#the-record-of-a-review) says, by the script, its lists and a comparison.

Held by TEST-016, in the check `weakened`: `a_weakened_test_is_a_finding_until_a_commit_says_why` and `a_test_that_is_commented_out_gated_or_unplanted_is_found`, in [`tools/xtask/tests/xtask/change.rs`](../../../../tools/xtask/tests/xtask/change.rs), and the four tests of [`change/namesakes.rs`](../../../../tools/xtask/tests/xtask/change/namesakes.rs) beside it.

## A finding that is let stand says why

**A finding is mended. One that cannot be mended in its change is listed in [`known.toml`](../../../../known.toml), with a reason, and the list only shrinks,** so that what is let stand is chosen, and is not forgotten.

An entry names a rule, a file, how many findings of that rule the file holds, and why they stand. `cargo xtask verify` holds back the findings that an entry names. The list is held in three ways:

- **An entry that a change adds, or whose `count` it raises, needs a trailer** in a commit of the change: `Known-Finding: <rule> <path> <reason>`.
- **An entry that names more than there is to find is a finding itself,** where every check ran, so that the list shrinks as the code is mended.
- **A file that holds more findings than its entry names shows them all,** since nobody can say which of them is the new one.

An entry whose rule opens with `render/` names faults of the design system's boards: the render, `ui/tools/render.ts`, holds them back and counts them by the last two rules, and `verify` asks for the trailer alone.

**The list and a suppression are for a rule on code, never for a test:** not for `test`, a test that fails; not for TEST-016, one that is skipped or weakened; and not for TEST-027, one that is slow. A test is mended at its cause, as this file's first section says. Nothing refuses such an entry, or a suppression of TEST-016: review does.

Held by KNOWN-001: `the_known_findings_only_shrink`, in the same file of tests, and `an_entry_of_the_render_s_is_left_to_the_render`, in [`change/rendered.rs`](../../../../tools/xtask/tests/xtask/change/rendered.rs) beside it; by the tests of [`known.test.ts`](../../../../ui/tools/tests/render/known.test.ts), for what the render does with one. What the list is never for is held by review.

## A generated file

A test that compares a committed file with its source fails after the source changes. The file is never edited by hand to pass it: run `cargo xtask gen`, and `pnpm --dir typescript/firstorder run generate` where a contract changed, read what they wrote, and commit it. Where the change takes something away from a published shape, `cargo xtask verify` refuses it as OUT-003. Most often the answer is to keep what was published, and add beside it; where the change is meant, its commit says so, as [the next section](#a-published-shape-that-narrows-says-why) does. [`types.md`](../../coding-style/references/types.md) of `coding-style` says how a published set grows.

Held by the check `gen`, for a stale file, and by OUT-003, for a shape that lost something.

## A published shape that narrows says why

**A change that takes from a published shape on purpose is named in a commit of the change, with the reason,** so that a reader of the older shape is never broken in silence.

The commit's message ends with a trailer:

```text
Shape-Change: <path> <reason>
```

`<path>` is the contract's file from the repository's root, as the finding's own line begins with it, such as `contracts/describe.json`. The reason names the release that holds the older shape, or says that none does. A trailer with no reason admits nothing. Any commit of the change may carry it, and one trailer answers for one file, whatever the change takes from it.

`cargo xtask schemas` compares each contract under `contracts/` with what it was where the change left `main`, each reference read as what it names, and each endpoint that a document of OpenAPI states as it is written there. `cargo xtask explain OUT-003` says what it holds of each, and what it does not see.

Held by OUT-003, in the check `schemas`: `a_shape_changed_on_purpose_says_so`, in [`tools/xtask/tests/xtask/change.rs`](../../../../tools/xtask/tests/xtask/change.rs), and `a_reference_to_another_contract_is_judged_under_the_file_that_makes_it`, in [`change/grown.rs`](../../../../tools/xtask/tests/xtask/change/grown.rs) beside it; for an endpoint, the tests of [`change/endpoints.rs`](../../../../tools/xtask/tests/xtask/change/endpoints.rs) and of its folder.
