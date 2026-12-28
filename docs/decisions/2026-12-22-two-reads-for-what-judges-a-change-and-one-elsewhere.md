# A change owes two reads where it changes what judges a change, and one elsewhere

Status: narrowed by 2026-12-27-a-scripts-change-is-read-by-its-script.md

## Context

Every change is read whole by someone who wrote none of it, and a change to a held path owes two such reads: [`REVIEW.md`](../../REVIEW.md#the-record-of-a-review). [`tools/xtask/door.toml`](../../tools/xtask/door.toml) lists the held paths, and `cargo xtask land` counts the records: LAND-001, in [`tools/xtask/rules.toml`](../../tools/xtask/rules.toml). No earlier record decided the list, so this one reverses none.

The list held the files that judge a change, the licences, every page of the specification under `docs/spec/`, and the root manifest, `Cargo.toml`.

- **A context's page states its laws, and each law arrives with the code and the test that hold it.** So a change to a context's rules changed its page, and owed two reads of the whole change, its code among them, for the sentences of one page.
- **So nearly every change to the program owed two reads.** Of the 42 pull requests from #39 to #89 that `main` took and that change a file under `crates/`, 37 changed a held path: 28 a page under `docs/spec/`, and 17 the root manifest. Under the list below, 26 of the 42 do. Counted from the files that GitHub lists for each.
- **The root manifest builds the tool that judges a change.** The tool, [`tools/xtask`](../../tools/xtask/Cargo.toml), is a member of the workspace that the manifest declares, and takes from it its edition, its Rust version, its lints, a shared dependency, its profiles and any patch table. CI builds the tool from the change's own head ([`.github/workflows/ci.yml`](../../.github/workflows/ci.yml), the job `plan`), so a change to the manifest is judged by a tool that it built. CI-001 names the manifest among what builds and runs the tool, with `.cargo`, `Cargo.lock` and `rust-toolchain.toml`.

## Decision

- **A held path is what judges a change, the page of the contexts, or a licence.** What builds the tool judges a change with it, so the root manifest stays on the list, as `.cargo` and `rust-toolchain.toml` do. The lock, `Cargo.lock`, which is generated, stays off it: what it brings in is judged by `cargo-deny` under the policy of [`deny.toml`](../../deny.toml), a held path.
- Of the specification the list keeps one page, [`docs/spec/contexts.md`](../spec/contexts.md): the contexts, their order, and the table of the words that change meaning, which points at each part's term. They change only in a pull request of their own, which the maintainer approves: [`docs/AGENTS.md`](../AGENTS.md). A context's own page is no held path.
- What a held path owes is as it was: two reads, all of CI, the maintainer in [`.github/CODEOWNERS`](../../.github/CODEOWNERS), and no edit by a session that can ask nobody. Any other change owes one read.
- One read is the least that a change owes. Whoever lands a change may ask a second read of it first.

## Alternatives

- **The list as it was.** Refused: the second read was spent on nearly every change, whatever it changed.
- **The root manifest off the list.** A change to it would have owed one read; another author's change to it would no longer have waited for the maintainer's approval; a change that Dependabot opens against the manifest and the lock alone would have landed on one read with no approval; a session that can ask nobody would have been free to edit it; and a lint's level lowered, or a crate dropped from the workspace's members, would have landed on one read. The tool's tests hold each lint's name and that each planted fault is still refused, never a lint's level: `every_lint_of_the_workspace_has_a_planted_fault` and `each_planted_fault_is_refused_by_its_own_rule_alone`, in [`tools/xtask/tests/xtask/planted.rs`](../../tools/xtask/tests/xtask/planted.rs). Refused: the manifest builds the tool, and a second read of what builds the tool is what the list is for. The guards that would make one read enough, a test of each lint's level and of the members, and the manifest's patches read as TOML, are more to keep than one entry of the list.
- **The published types, each context's ports and each store's migrations added to the list,** as what other code, or what is stored, is built on. Refused for now: most changes to the program add a published type, so of the same 42 pull requests 38 would still have owed two reads. No version of the program is released, so a type or a migration that one read passed is still mended by a later change. The question is asked again before the first release.
- **A second list, of paths that owe two reads and nothing else.** Refused: two lists and two words where one serves.

## Consequences

- A change to a context's rules, with the laws that its page gains, owes one read. Its one reader holds the page's sentences to the code, as question 6 of [`REVIEW.md`](../../REVIEW.md) asks.
- **A second read finds what a first one passed.** Under this list such a fault of a change that owes one read lands, and is found later: by a test, by a later read, or in use.
- A change that adds a crate to the workspace lists it in `members` of the root manifest, and still owes two reads. A dependency from outside is written in its crate's own manifest and in `Cargo.lock`, neither of them held, and owes one read and the check `dependencies`. It owes two where it changes a held path: [`deny.toml`](../../deny.toml), for a driver's line or a new licence; the root manifest, for a dependency that crates share under `[workspace.dependencies]`; or the tool's own manifest, under `tools/xtask`.
- A change to a context's page alone owes the checks of the whole repository and no member's, where it owed all of CI: the member `docs` owes no check of its own. The list of known findings is not judged on such a run. Held by CI-001.
- A change to a context's page that someone else opens no longer waits for the maintainer's approval on GitHub.
- A session that can ask nobody may edit a context's page. Held by HOOK-001.
- Held by LAND-001, HOOK-001 and CI-001, and by the tests `the_files_that_judge_a_change_are_written_with_leave` and `the_code_owners_are_the_held_paths`.
