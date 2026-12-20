# The merge that judges a record of a review is git's own, and a merge whose conflict was resolved owes a read of its resolution alone

Status: accepted

## Context

This narrows [`2026-12-20-a-record-counts-for-a-head-whose-tree-is-its-merge-with-main.md`](2026-12-20-a-record-counts-for-a-head-whose-tree-is-its-merge-with-main.md), by which a record of a review counts for a later head where git's merge of the commit that it names with the tip of `main`, with no resolution by hand, gives the head's tree. It left open which merge is git's, and what a head owes after a merge whose conflict was resolved.

Git merges a file by its built-in merge unless the file's attributes name a merge driver, and its settings define the drivers; a setting, `merge.default`, can name the driver of every file that no attribute names (git 2.38.0, `Documentation/gitattributes.txt`, "Performing a three-way merge", outside this repository). Git reads attributes from the tree's `.gitattributes`, the checkout's `.git/info/attributes`, the user's file of attributes and the machine's; and settings from the checkout's, the user's, the machine's, and those that the program that runs git passes it. A driver of the user's or of the machine's can settle a conflict that the built-in merge leaves, so that a merge which another machine finds a conflict in is clean on that one. A name that no setting defines is the built-in merge for a user's driver; git's own `union`, which keeps the lines of both sides, needs no setting. Other settings change a merge with no driver, as `merge.directoryRenames` does where one side moved a folder that the other added to.

A forge runs no merge driver of a user's: GitLab runs no custom merge driver on its hosted offerings, and on a self-managed one only those that its administrator defines in the server's configuration (GitLab's documentation, "Git attributes", <https://docs.gitlab.com/user/project/repository/files/git_attributes>, outside this repository).

Gerrit carries an approval to a new patch set that is a trivial rebase, one whose rebase "did not require git to perform any conflict resolution" (Gerrit Code Review 3.15, `Documentation/config-labels.txt`, <https://gerrit-review.googlesource.com/Documentation/config-labels.html>, outside this repository).

`git show --remerge-diff` merges the two parents of a merge commit again into a tree of its own, conflict markers and all, and shows how the merge commit differs from it (git 2.38.0, `Documentation/diff-options.txt`, outside this repository): what a hand or a tool did where git's merge found a conflict, and anything else that the merge changed.

## Decision

- The merge that judges a record of a review is git's own: its built-in merge, with its own defaults. `land` runs it with no setting of the machine's or of the user's, neither settings nor attributes, and with none that the program that runs git gives, by `git -c` or another tree's attributes. Still in force are the checkout's own `.git/config` and `.git/info/attributes`, the tree's `.gitattributes`, and git's version. One function of [`tools/xtask/src/ci/land/git.rs`](../../tools/xtask/src/ci/land/git.rs) runs git so.
- A merge whose conflict a hand or a tool resolved is not git's own, and its resolution is how it differs from git's own merge of its parents. Where the commits since a read are merges of `main` and one of them resolved a conflict, the head owes a read of each such resolution alone, and the record of that read names the head, as any record does. A held path still owes two records that count for the head. A commit of the author's own after a read owes a read of the head, as before.
- `cargo xtask resolution <merge>` prints a merge's resolution through that same function, so that what a reader reads and what `land` judges are merged alike; on a merge that is git's own, it says so in a line. [`REVIEW.md`](../../REVIEW.md#the-record-of-a-review) states the rule, under "The head that it counts for".

## Alternatives

- **The settings of the machine that runs `land`, as before.** Refused: a record would count for a head that a driver of that machine made, which a forge and another machine find a conflict in.
- **The attributes set aside alone,** which sets aside every driver that the user's or the machine's attributes name. Refused: a setting changes a merge with no attribute, as `merge.default` and `merge.directoryRenames` do.
- **The settings set aside alone.** Refused: git's own `union`, named in the user's attributes, needs no setting.
- **The reader's command written in `REVIEW.md`,** in place of a command of the tool. Refused: it names three variables and a setting, in one shell's form, and it could differ from what `land` sets aside with no test to see it.
- **A read of the whole head after a resolved merge, as the rule was.** Refused: the read commit was read, and what `main` brings was judged when it landed, so the resolution is all that a hand or a tool made since.

## Consequences

- A head that a driver or a setting of the user's or the machine's merged no longer lands on the record of the commit before it: its resolution is read, or the head.
- Git reads `safe.directory` from the settings that are set aside, so `land`'s merge, and `resolution`, fail in a checkout that another account owns: `land` exits 2, and counts no record.
- The checkout's own settings and attributes, the tree's `.gitattributes`, and git's version still change git's merge: LAND-001 says so among what it does not see. The tree's `.gitattributes` names no merge today.
- A read of a resolution does not show what the merged change does beside it, which `ci-ok` on the head runs.
- Held by LAND-001, and by the tests of [`tools/xtask/tests/xtask/land/own.rs`](../../tools/xtask/tests/xtask/land/own.rs): a driver of the user's, git's own `union` in the user's attributes, another tree's attributes, a setting of the user's and one of the program that runs git each merge a pair that git's own merge finds a conflict in, and the record of the read commit counts for nothing; `resolution` prints the conflict of a merge resolved by hand and of one that a driver made, says that a merge of git's is git's own, and refuses what names no merge of two parents. No test holds the setting aside of the machine's own files of settings and attributes, whose places git fixes when it is built.
