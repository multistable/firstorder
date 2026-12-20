# A record of a review counts for a head that differs from the commit that was read by merges of `main` alone

Status: accepted

## Context

A record of a review named the head's full id, as [`REVIEW.md`](../../REVIEW.md#the-record-of-a-review) gave it, and `cargo xtask land` counted only the records that named the head: LAND-001, in [`tools/xtask/rules.toml`](../../tools/xtask/rules.toml). `land` also refuses a branch that is behind `main`, and a pushed branch is never rebased, so a branch takes `main` in by a merge commit ([`CONTRIBUTING.md`](../../CONTRIBUTING.md#how-a-change-is-made)), which is a new head.

So each landing put every other open change behind `main`, and each of those then owed a merge of `main` and a new read of the new head: one read, or two for a change to a held path. A merge of `main` that git makes alone changes nothing that a reader read: what the change adds to `main` is the same, and what `main` brings was judged when it landed. The new read accepts again what was accepted.

`land` reads every fact of a pull request from GitHub, by `gh`, and never from the checkout ([`tools/xtask/src/ci/land.rs`](../../tools/xtask/src/ci/land.rs)). A merge is judged on git's objects. An object is named by its id: a commit's id names its tree and its parents, so the objects that the checkout holds or fetches for an id that GitHub gave are those that GitHub holds.

## Decision

- A record counts for the head where the commit that it names is the head, or where merging that commit with the tip of `main`, by git with no resolution by hand, gives the head's tree. `REVIEW.md` is the rule's home, under "The head that it counts for"; `land` holds it with `git merge-tree --write-tree`, in [`tools/xtask/src/ci/land/git.rs`](../../tools/xtask/src/ci/land/git.rs).
- A change to a held path still owes two records, and each counts in either way.
- A record names a commit by its full id, 40 lowercase hex characters. Any other name, such as a short id, counts for nothing, so that only an id reaches git.
- A commit that the checkout does not hold is fetched from `origin` by its id. A commit that cannot be fetched, or a merge that conflicts, counts for nothing, and the refusal's move is a read of the head and its record.
- The rest of `land` stands: `ci-ok` passed on the head itself, the branch is not behind `main`, no thread is open, and the merge names the head.

## Alternatives

- **Readers read again, as the rule was.** Refused: every landing costs each other open change a read of what was already accepted, and a change to a held path two. It stays the rule where a merge needed a hand, or where anything else was added after the read.
- **A patch id in place of a tree:** the read commit holds where `git patch-id` gives its change, against where it left `main`, the same id as the head's change against `main`. Tried on a repository of two files. The change wrote `"a c"` for `"a b"` in one file, and `main` changed a line of the other; the head merged `main` and, by hand in that merge, wrote `"ac"`. `git patch-id --stable` gave both changes the same id, since a patch id ignores whitespace, so it passes that merge resolved by hand; git's own merge of the read commit with `main` gave another tree than the head's. `git patch-id --verbatim` keeps whitespace and refused that merge, but it refused a clean merge too, in which `main` had changed a line two above the change: a patch id hashes the lines around a change, and those were `main`'s. The tree of git's own merge was the head's there. Refused: it is too loose by default and too strict without.
- **GitHub's merge queue,** which merges each change with `main` and with the changes queued ahead of it, and runs the required checks on that merge, so that no branch needs to be current. Refused: the queue merges in place of `land`, so the way to `main` would be GitHub's rules and not this repository's judge. Those rules count approving reviews, which an agent never gives ([`GOVERNANCE.md`](../../GOVERNANCE.md)), and no record, which is a comment; and `ci-ok` would pass on a commit that the queue makes, and never on the head that was read and that the merge names.

## Consequences

- A head that merged `main` alone lands on the records of the commit that was read, and no read is spent again on it. A merge resolved by hand, or any other commit after the read, owes a read of the new head, as before.
- What a merge of `main` changes in how the read change behaves is judged by `ci-ok` on the head, and by no reader: LAND-001 says so among what it does not see.
- `land` asks git for objects, and may fetch from `origin`. Where `origin` cannot give a commit, its record counts for nothing, and the refusal says to read the head.
- Held by LAND-001, and by the tests of [`tools/xtask/tests/xtask/land/merged.rs`](../../tools/xtask/tests/xtask/land/merged.rs): a record before one merge of `main`, before two, and of a commit picked onto a branch of its own, holds; before a merge resolved by hand, before a commit of the author's own, of another pull request's commit, of a commit that cannot be fetched, by a name that is no full id, and in an edited comment, it does not; and a held path counts a record of each kind as two.
