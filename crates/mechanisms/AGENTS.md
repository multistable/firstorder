Closed languages and their readers, which know no word of the program.

The row `mechanisms`: `diffs/`, the diffs of git, in the package `firstorder-diffs`, for which this hub speaks too; and `webhooks/`, webhooks as Standard Webhooks states them, in the package `firstorder-webhooks`, which has a hub of its own.

## Rules

- **A mechanism imports nothing of the workspace but `utils`, and takes no type of `wire`:** its words and its types are its own, so that any part may use it and it changes for no part's reason. Held by MAP-001.
- **A mechanism reads its language as that language's own tool reads it, byte for byte, where that tool is the source:** a diff is bytes, never text, and a patch id is what `git patch-id` prints, so that the program and git never disagree about one input. Held by the tests of `diffs/`, whose expected values git printed.

## Map

<!-- begin generated map -->
- [`diffs/`](diffs/): the diffs of git, read as git reads them. Today, a diff's two patch ids.
- [`webhooks/`](webhooks/AGENTS.md): webhooks as Standard Webhooks states them: a message signed and verified, when its next try is due, and a sender that connects only to an address that it judged.
<!-- end generated map -->
- [`diffs/src/patch_id.rs`](diffs/src/patch_id.rs): `patch_ids`, a diff's two patch ids.

## Language

Owns:

- **patch id**: git's sum of what a diff changes, apart from where its hunks stand and from the order of its text files, as `git patch-id` prints it. A diff has two, both always computed: **stable**, which `--stable` prints and where whitespace does not count, and **verbatim**, which `--verbatim` prints and where every byte counts. It is another word than landing's **patch**, which is what one pull changes.

Reads from git: diff and hunk, in git's own sense; this row needs no owner for them.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-diffs  # the crate's tests
```
