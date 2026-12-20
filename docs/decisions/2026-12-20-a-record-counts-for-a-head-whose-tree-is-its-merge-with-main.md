# A record of a review counts for a later head whose tree is git's merge of the commit that was read with `main`

Status: narrowed by 2026-12-20-the-merge-that-judges-a-record-is-gits-own.md

## Context

A record of a review named the head's full id, as [`REVIEW.md`](../../REVIEW.md#the-record-of-a-review) gave it, and `cargo xtask land` counted only the records of a review that named the head: LAND-001, in [`tools/xtask/rules.toml`](../../tools/xtask/rules.toml). `land` also refuses a branch that is behind `main`, and a pushed branch is never rebased, so a branch takes `main` in by a merge commit ([`CONTRIBUTING.md`](../../CONTRIBUTING.md#how-a-change-is-made)), which is a new head.

So each landing put every other open change behind `main`, and each of those then owed a merge of `main` and a new read of the new head: one read, or two for a change to a held path. A merge of `main` that git makes alone leaves the lines that the change adds to `main` as they were read, and what `main` brings was judged when it landed. The new read accepts again what was accepted; only the merge's message is new.

`land` reads every fact of a pull request from GitHub, by `gh`, and never from the checkout ([`tools/xtask/src/ci/land.rs`](../../tools/xtask/src/ci/land.rs)). A merge is judged on git's objects. An object is named by its id: a commit's id names its tree and its parents, so the objects that the checkout holds or fetches for an id that GitHub gave are those that GitHub holds.

## Decision

- A record of a review counts for the head where the commit that it names is the head, or where git's merge of that commit with the tip of `main`, with no resolution by hand, gives the head's tree. `REVIEW.md` is the rule's home, under "The head that it counts for"; `land` holds it with `git merge-tree --write-tree`, in [`tools/xtask/src/ci/land/git.rs`](../../tools/xtask/src/ci/land/git.rs).
- The records of a review are judged only on a head that holds the tip of `main`. Where the head is behind, `land` says that, and not that its records are short.
- A change to a held path still owes two records of a review, and each counts in either way.
- A record of a review names a commit by its full id, 40 lowercase hex characters. Any other name, such as a short id, counts for nothing, so that only an id reaches git.
- What the checkout lacks of the head and of the named commit is fetched from `origin` by its id. A named commit that `origin` does not hold, or whose merge with `main` conflicts or gives another tree, counts for nothing, and the refusal's move is a read of the head. A git that cannot fetch the head, read its tree, or end the merge with a tree or a conflict is a tool that failed, and `land` exits 2.
- The rest of `land` stands: `ci-ok` passed on the head itself, no thread is open, and the merge names the head.

## Alternatives

- **Readers read again, as the rule was.** Refused: every landing costs each other open change a read of what was already accepted, and a change to a held path two. It stays the rule wherever git's merge does not give the head's tree.
- **A patch id in place of a tree:** a record of a review counts where `git patch-id` gives the read change, against where it left `main`, the same id as the head's change against `main`. Tried on a repository of two files. The change wrote `"a c"` for `"a b"` in one file, and `main` changed a line of the other; the head merged `main` and, by hand in that merge, wrote `"ac"`. `git patch-id --stable` gave both changes the same id, since a patch id ignores whitespace, so it passes that merge resolved by hand; git's own merge of the read commit with `main` gave another tree than the head's. In a clean merge in which `main` had changed a line two above the change, `--stable` gave the two changes different ids, since a patch id hashes the lines around a change, and those were `main`'s; git's own merge gave the head's tree. `--verbatim` keeps whitespace, and refuses both. Refused: by default a patch id is too loose and too strict at once, and with `--verbatim` too strict.
- **GitHub's merge queue,** which merges each change with `main` and with the changes queued ahead of it, and runs the required checks on that merge, so that no branch needs to be current. Refused: the queue merges in place of `land`, by which alone a session lands a change ([`.claude/rules/landing.md`](../../.claude/rules/landing.md)), so what reaches `main` would be decided by GitHub's rules, which know nothing of a record of a review, a comment; and `ci-ok` would pass on a commit that the queue makes, and never on the head that the merge names.

## Consequences

- A head whose tree is git's merge of the commit that was read with `main` lands on the records of that commit, and no read is spent again on it. A head whose tree git's merge does not give owes a read of the new head, as before: after a merge whose conflict was resolved by hand, after a commit of the author's own, or after merges of `main` made in steps that git's one merge does not equal.
- No record of an earlier commit counts while the head is behind `main`: the branch takes `main` in first.
- A record of a review that counts for a later head does not show what was added after the read and leaves git's merge as it was: an empty commit, a commit and its revert, a rebase or a pick. Nor does it show the message of any commit after the read, whose trailers, such as `Test-Change`, `land` carries into `main`. `REVIEW.md` says so among what a record does not show, and LAND-001 among what it does not see.
- What git's merge changes in how the read change behaves is judged by `ci-ok` on the head, and by no reader.
- `land` asks git for objects, and may fetch from `origin`. Git's own settings in the checkout can change its merge.
- Held by LAND-001, and by the tests of [`tools/xtask/tests/xtask/land/merged.rs`](../../tools/xtask/tests/xtask/land/merged.rs): a record of the read commit counts for a head that merged `main` into it once, twice, or into a pick of it; it counts for nothing before a merge resolved by hand or a commit of the author's own, where it names another pull request's commit, a commit that `origin` does not hold, an object that is no commit or a commit that shares no history with `main`, where it names a commit by anything but its full id, and where it was edited; on a head behind `main` no record is judged; a git that cannot answer is a tool that failed; and a held path counts a record of each kind as two.
