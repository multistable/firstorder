# A published shape loses something only in a change whose commit names its file and why, in a `Shape-Change` trailer

Status: accepted

## Context

- **A published shape only grows.** No field and no known value is taken away, none changes its type, and a type that was published requires no field that it did not: OUT-003 in [`tools/xtask/rules.toml`](../../tools/xtask/rules.toml), and the rule of [`crates/wire/AGENTS.md`](../../crates/wire/AGENTS.md). The check `schemas`, [`tools/xtask/src/checks/grown.rs`](../../tools/xtask/src/checks/grown.rs), compares each contract under `contracts/` with what it was where the change left `main`.
- **The check had one way past it, and that way outlived the change.** A change that meant to alter a shape could only add the finding to the list of known findings, [`tools/xtask/src/known.rs`](../../tools/xtask/src/known.rs). An entry stays on the list after its change lands, and holds back the same finding in every change after it until a change takes the entry out.
- **The check now reads a trailer, and no record said so.** `grown.rs` drops a contract's findings where a commit of the change says `Shape-Change` of that contract with a reason. This loosens a rule that every contract is held to, and [the folder's README](README.md) gives that a record.
- **Nothing is released yet.** The registries hold placeholders, and development builds are pre-releases of one commit each: [`packaging/README.md`](../../packaging/README.md).
- **Shapes are still being found.** A field published ahead of the code that reads it may prove wrong once that code is written, and a known value is renamed where its word is. Keeping the old shape beside the new one, under another name, carries a mistake into every release that follows.

## Decision

- **A change that takes something from a published shape on purpose says so in one of its commits,** with a trailer among those that end the commit's message: `Shape-Change: <path> <reason>`.
  - `<path>` is the contract's file from the repository's root, such as `contracts/describe.json`.
  - The reason names the release that holds the older shape, or says that none does.
  - Any commit of the change may carry it.
- **One trailer answers for one file, in one change.** It excuses that file of every finding of OUT-003 that the change brings. These are a field or a known value taken away, a type changed, a field newly required, the schema gone, and a shape that the check cannot compare.
- **The trailer has a bound.** The check still refuses a file's losses where:
  - its trailer gives no reason;
  - its trailer names another file;
  - its trailer is in a commit made before the change left `main`, which is not the change's own;
  - no trailer names it at all.

  The trailer does not touch the check `gen`. The contract must still be what its type in `crates/wire` writes.
- **The merge carries the trailer.** Landing writes each `Shape-Change` trailer of the change's commits into the merge's message, so that the history of `main` names each loss and why: [`tools/xtask/src/ci/land/words.rs`](../../tools/xtask/src/ci/land/words.rs).
- **Before the first release, a shape may lose something.** No release holds a shape yet, so no reader has been promised one. A development build is no release, so the reason says that none holds the older shape.
- **After the first release, the trailer's reason names the release that holds the older shape.** What else a loss then owes is not decided here.
- **Wire's rule reads with this record.** "A published shape only grows" holds of every change that names the file in no such trailer. A change that names it is excused for that file, and the rule's homes are to name the trailer.

## Alternatives

- **An entry in the list of known findings.** Refused. It outlives the change that needed it, and holds back the same finding in later changes that never asked for it.
- **No way past the check before the first release.** Refused. A shape found wrong would be kept beside its successor in every release, and a renamed word would be published under both names.
- **A trailer for the whole folder, or the pull request's description in place of a commit.** Refused. One trailer for each file lets a reader of the history see each shape that lost something. A description is not part of the commits that the check reads, and landing carries only the commits' trailers.
- **The check judging the reason.** Refused. Whether a release holds a shape is a fact that the check cannot read. It reads that a reason is there, and review reads whether it is true.

## Consequences

- A program built against a development build may find a field gone in the next one. The merge's message on `main` names the file and the reason.
- The check cannot tell a true reason from a false one. Review holds it.
- Held by OUT-003, in the check `schemas`: `a_shape_changed_on_purpose_says_so`, in [`tools/xtask/tests/xtask/change.rs`](../../tools/xtask/tests/xtask/change.rs). The change that gave the check its trailer wrote when the trailer is owed into [`changing-a-test.md`](../../.agents/skills/writing-tests/references/changing-a-test.md#a-published-shape-that-narrows-says-why), and that guide stays its home.
- The rule's other homes still say that a shape only grows, and do not name the trailer: wire's hub, OUT-003's own sentence, the fix of the check `schemas` in `members.toml`, and the section on a published shape in the `writing-the-specification` skill's [`a-change.md`](../../.agents/skills/writing-the-specification/references/a-change.md#a-published-shape). The changes that own them name it, and point here.
