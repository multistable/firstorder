# A change owes two reads where it changes what judges a change, and one elsewhere

Status: accepted

## Context

Every change is read whole by someone who wrote none of it, and a change to a held path owes two such reads: [`REVIEW.md`](../../REVIEW.md#the-record-of-a-review). [`tools/xtask/door.toml`](../../tools/xtask/door.toml) lists the held paths, and `cargo xtask land` counts the records: LAND-001, in [`tools/xtask/rules.toml`](../../tools/xtask/rules.toml). No earlier record decided the list, so this one reverses none.

The list held the files that judge a change, the licences, every page of the specification under `docs/spec/`, and the root manifest, `Cargo.toml`.

- **A context's page states its laws, and each law arrives with the code and the test that hold it.** So a change to a context's rules changed its page, and owed two reads of the whole change, its code among them, for the sentences of one page.
- **A change that adds a crate or a dependency changes the root manifest,** and owed two reads for a line of it.
- **So nearly every change to the program owed two reads.** Of the 41 pull requests from #39 to #89 that `main` took and that change a file under `crates/`, 36 changed a held path: 27 a page under `docs/spec/`, and 17 the root manifest. Under the list below, 17 of the 41 do. Counted from the files that GitHub lists for each.
- **The root manifest judges a change by its lints alone, and the tool's own tests already hold those.** Each lint that the manifest switches on has a planted fault, or a reason for none: the test `every_lint_of_the_workspace_has_a_planted_fault`. And the test `each_planted_fault_is_refused_by_its_own_rule_alone` fails where a fault is no longer refused. Both are in [`tools/xtask/tests/xtask/planted.rs`](../../tools/xtask/tests/xtask/planted.rs). Tried on this change: with `unwrap_used` set to `allow` in the manifest, the second test fails, and names the fault of that lint as one that no check refuses. The tests are of `tools/xtask`, a held path. What a dependency may be is the policy of [`deny.toml`](../../deny.toml), a held path too.

## Decision

- **A held path is what judges a change, or a licence.**
- Of the specification the list keeps one page, [`docs/spec/contexts.md`](../spec/contexts.md): the contexts, their order, and the table of words, which each context's own page is held to. A context's own page is no held path.
- The root manifest leaves the list.
- What a held path owes is as it was: two reads, all of CI, the maintainer in [`.github/CODEOWNERS`](../../.github/CODEOWNERS), and no edit by a session that can ask nobody. Any other change owes one read.
- One read is the least that a change owes. Whoever lands a change may ask a second read of it first.

## Alternatives

- **The list as it was.** Refused: the second read was spent on nearly every change, whatever it changed.
- **The published types, each context's ports and each store's migrations added to the list,** as what other code, or what is stored, is built on. Refused for now: most changes to the program add a published type, so of the same 41 pull requests 36 would still have owed two reads. No version of the program is released, so a type or a migration that one read passed is still mended by a later change. The question is asked again before the first release.
- **The root manifest held only where its lints change.** Refused: `land` would read what a file says to count its records, where it reads only which files changed; and the tests of the tool hold the lints already.
- **A copy of the lints under `tools/xtask`, held equal to the manifest by a test.** Refused: a second copy of one fact, kept in step.
- **A second list, of paths that owe two reads and nothing else.** Refused: two lists and two words where one serves.

## Consequences

- A change to a context's rules, with the laws that its page gains, owes one read. Its one reader holds the page's sentences to the code, as question 6 of [`REVIEW.md`](../../REVIEW.md) asks.
- **A second read finds what a first one passed.** Under this list such a fault of a change that owes one read lands, and is found later: by a test, by a later read, or in use.
- A change to a context's page alone owes the checks of the whole repository and no member's, where it owed all of CI: the member `docs` owes no check of its own. A change to the root manifest still owes all of CI, as a file of no member. Held by CI-001.
- The members, the dependencies and the profiles of the root manifest are read once, and a change to them that someone else opens no longer waits for the maintainer's approval on GitHub. A change that Dependabot opens against the manifest and the lock alone owes one read, and no such approval, which LAND-001 asks of Dependabot for a held path. An action's update still waits, since `.github` is held.
- A session that can ask nobody may edit a context's page and the root manifest. Held by HOOK-001.
- A lint that is taken out of the manifest, or switched off there, is refused by the tool's tests and by nothing else: a change that also took its planted fault away would change `tools/xtask`, and owe two reads.
- Held by LAND-001, HOOK-001 and CI-001, and by the tests `the_files_that_judge_a_change_are_written_with_leave` and `the_code_owners_are_the_held_paths`.
