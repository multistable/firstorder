The diffs of git, read as git reads them. Today, a diff's two patch ids.

The crate `diffs/`, the package `firstorder-diffs`, of the row `mechanisms`, whose [hub](../AGENTS.md) its rules join.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/patch_id.rs`](src/patch_id.rs): `patch_ids`, a diff's two patch ids.

## Language

Owns:

- **patch id**: git's sum of what a diff changes, apart from where its hunks stand and from the order of its text files, as `git patch-id` prints it. A diff has two, both always computed: **stable**, which `--stable` prints and where whitespace does not count, and **verbatim**, which `--verbatim` prints and where every byte counts. It is another word than landing's **patch**, which is what one pull changes.

Reads from git: diff and hunk, in git's own sense; this crate needs no owner for them.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-diffs  # the crate's tests
```
