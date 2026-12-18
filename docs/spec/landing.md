# landing

Whether a change may merge, and merging it. landing is a core context, and the second of [the four](contexts.md#3-the-order) from the top: it may use board and access.

## Language

Owns:

- **pull**: one pull request of a card, as the forge holds it. The forge is the service that holds the repositories and their pull requests.
- **change**: every pull of one card, over every repository that it touches, judged as one, and landed in the order of its repositories.
- **patch**: what one pull changes, apart from where it stands on its base. A pull that only caught up with its base carries the same patch.
- **pin**: what ties a decision to the exact thing that was decided on: a merge to the head that was judged, a sign-off to the patches that were seen.
- **sign-off**: an engineer's go for a whole change, as they saw it.
- **verdict**: what judging a change answers: it may merge; or it waits, for one of a closed set of reasons; or its landing ended, merged, refused or out of time.
- **mark**: a status that the program sets on a commit, which the forge, a queue and a release take as the program's decision on that commit. `prod-hold` is the mark that keeps a merged change from production.
- **repository**: one repository that a change may touch, with what the policy says of it: its place in the order, the statuses it requires, how it merges and when it counts as landed.
- **order**: the sequence in which the repositories of one change land.
- **queue**: a merge queue that a repository merges through, which the program asks to take a pull, and may ask to let it go.
- **status**: a result that the forge reports on a pull or on a commit: what the forge calls a check, a conflict, a review.

Reads from below: from board, card, tag, check, stage and policy; from access, actor and role (of a person). Each keeps its owner's sense, and reaches landing in the published language.

Translates at: its infrastructure layer, where the forge's answer is read: what the forge calls a check becomes a status, and its states of a pull request become a pull's.

Never says: check, for what the forge reports of a pull or of a commit, which is a status; hold, for what keeps a merged change from production, which is a mark; lane; ledger.

## Laws

A law is a statement of this page that code keeps and a named test holds. It enters the page in the change that brings both. This page states none.
