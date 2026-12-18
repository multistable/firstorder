# How a change lands

A change ends at a pull request that someone else has read: never at a commit, and never at a push.

- **How a change is made, and what a commit ends with:** [`CONTRIBUTING.md`](../../CONTRIBUTING.md).
- **`cargo xtask verify` exits 0 before a push.** Once `cargo xtask doctor --install` has set git's hook, a push runs it, and CI runs it on the pull request. Skip neither.
- **Someone who did not write the change reads it,** as [`REVIEW.md`](../../REVIEW.md) says, and leaves the record of the review that it describes. A change to a held path waits for two.
- **It is squashed as it merges, at the commit that was read.** [`GOVERNANCE.md`](../../GOVERNANCE.md) says who merges, and what waits for the maintainer.

This card points, and copies nothing.
