# How a change lands

A change ends on `main`, landed from a pull request that someone else has read: never at a commit, and never at a push.

- **Whose name your commit carries, and what it ends with:** the row of the open-source project's agents in [`CONTRIBUTING.md`](../../CONTRIBUTING.md#who-answers-for-a-contribution).
- **`cargo xtask verify --fast` exits 0 before a push.** Once `cargo xtask doctor --install` has set git's hook, a push of the commit that is checked out runs it, and no test: [`tools/hooks/pre-push`](../../tools/hooks/pre-push) says what it does not judge. On the pull request, CI runs the checks that the change owes, its tests among them, and `ci-ok` answers for the whole run: CI-001.
- **The description fills each section of [the template](../../.github/pull_request_template.md).**
- **Someone who did not write the change reads it,** says what it found in the pull request's conversation, by `gh pr comment`, and leaves the record of the review: [`REVIEW.md`](../../REVIEW.md).
- **A session lands a change by `cargo xtask land <number>`, and by nothing else.** Run from `main` as GitHub has it, it merges by squash at the head that it judged, or prints each refusal with the move that clears it: LAND-001. With `--check` it says what the change still owes, and merges nothing.
- **A coding session that is started here approves no review, and merges in no other way:** its guard refuses `gh pr merge`, a merge or an auto-merge by `gh api`, and an approving review by `gh pr review` or `gh api`. `cargo xtask explain HOOK-001` says what it does not see.
- **Who merges, and what waits for the maintainer:** [`GOVERNANCE.md`](../../GOVERNANCE.md); for a change from outside, step 5 of [`CONTRIBUTING.md`](../../CONTRIBUTING.md#how-a-change-is-made).

This rule card points: the file or the rule that a line names is the home of what the line says, and holds where the two differ.
