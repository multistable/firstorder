# How a change lands

A change ends at a pull request that someone else has read: never at a commit, and never at a push.

- **Whose name a commit of yours carries, and what it ends with:** the row of the project's agents in [`CONTRIBUTING.md`](../../CONTRIBUTING.md#who-answers-for-a-contribution).
- **`cargo xtask verify` exits 0 before a push.** Once `cargo xtask doctor --install` has set git's hook, a push of the commit that is checked out runs it: [`tools/hooks/pre-push`](../../tools/hooks/pre-push) says what the hook does not judge. On the pull request, CI runs the checks that the change owes, and its last job, `ci-ok`, answers for the whole run: CI-001.
- **Someone who did not write the change reads it,** and leaves the record of the review: [`REVIEW.md`](../../REVIEW.md).
- **A coding session that is started here merges nothing, and approves no review.** Its guard refuses both, and `cargo xtask explain HOOK-001` says what the guard does not see. The session hands the pull request over, and says what it ran and what is left open.
- **Who merges, and what waits for the maintainer:** [`GOVERNANCE.md`](../../GOVERNANCE.md).

This rule card points: the file that a line names is the home of what the line says, and holds where the two differ.
