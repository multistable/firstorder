---
name: shipping
description: "How a finished change goes from its branch to `main`: verify, the commit, the push, the pull request and its four sections, the read by someone who did not write it and its record, the wait for `ci-ok`, and `cargo xtask land`, with what to do when a step refuses. Use when a change on a branch is done, when you are asked to ship, land, push or open a pull request, or when `ci-ok` or `land` refuses one."
---

# Shipping

A change is done when it is on `main`, and no sooner: not at the last edit, not at the commit, not at a green check. This file is the one home of the steps between, in their order. Each rule that a step rests on lives where its link leads, and is not said again here.

## Before the first step

1. **A change travels on a branch of its own.** `git branch --show-current` names it. On `main`, move the work to a branch first, with `git switch -c <name>`; where it names none, the head is on no branch: stop, and say so.
2. **Know whose account you push as.** The open-source project's agents open and land their changes under the maintainer's account, as [`GOVERNANCE.md`](../../../GOVERNANCE.md) says, and `land` lands what an owner or a member of the repository opened, or Dependabot, and nothing else. Under any other account, follow the steps as far as the pull request, land nothing, and report that it waits for the maintainer: step 5 of [`CONTRIBUTING.md`](../../../CONTRIBUTING.md#how-a-change-is-made).

## The steps

1. **Verify.** `cargo xtask verify` exits 0. A finding is mended in the code, never passed over. [`CONTRIBUTING.md`](../../../CONTRIBUTING.md#build-and-check) says what a first run costs, and what each exit means.
2. **Commit all that the change holds, and nothing else.**
   - Stage each file by its name. Nothing private goes into the tree: no secret, no scratch file, no build output, no path of your machine, nothing of another repository.
   - The message ends with the trailers of your row in [`CONTRIBUTING.md`](../../../CONTRIBUTING.md#who-answers-for-a-contribution), and with `Test-Change`, `Known-Finding` or `Shape-Change` where the change owes one: [`changing-a-test.md`](../writing-tests/references/changing-a-test.md).
   - Read the message back with `git log -1 --format=%B`. Every line of it is public.
3. **Take in `main`.** `git fetch origin`, then `git merge origin/main` where `origin/main` holds a commit that the branch does not. A pushed branch is never rebased, and a push is never forced. Run `cargo xtask verify` again on the merged tree.
4. **Push the branch,** by its name. Git's hook runs `cargo xtask verify --fast` first, which runs no test, as the card [`landing.md`](../../../.claude/rules/landing.md) says. Where it refuses the push, mend what it found, commit, and push again: no option skips it.

   ```sh
   git push origin HEAD:<branch>  # the branch of the change, never `main`
   ```

5. **Open the pull request, ready,** or use the one that the branch has (`gh pr view`):

   ```sh
   gh pr create --base main --head <branch> --title '<title>' --body-file <file>  # the four sections, each filled
   ```

   - **The title** is what `land` makes the first line of the commit on `main`, so it is written as one.
   - **The description** fills the four sections of [the template](../../../.github/pull_request_template.md), each as its comment asks. Under "The gates", give each command with what it printed.
   - **Under "The review",** write only that nobody has read the change yet: step 6 of `CONTRIBUTING.md` says who writes it in the end.
   - **Where the read was made before the pull request is opened,** open it with "The review" already written, and post the record as a comment, which starts nothing. Steps 6 and 7 are then done.
6. **Have it read,** by someone who wrote none of it. [`triaging-review`](../triaging-review/SKILL.md) says how a read is started and how each finding gets its verdict; [`REVIEW.md`](../../../REVIEW.md#the-record-of-a-review) says what the record is, which head it counts for, and which change owes two. A fix is a new commit, pushed: the head moves, and the record names the new one.
7. **Write "The review",** where you are the one who lands: who read the change, at which commit, what they found, and what was done about each finding. Fetch the description, change that one section, and write it back:

   ```sh
   gh pr view <number> --json body --jq .body > <file>  # the description as it stands
   gh pr edit <number> --body-file <file>  # the same, with "The review" written
   ```

   An edit of the description starts CI again on the same commit, and `land` reads the newest `ci-ok`. So write the section once, after the last record and before the wait.
8. **Wait for `ci-ok`,** the job that answers for the whole run of CI. `land` waits for nothing, so the wait is yours: as a command in the background, and then a look at the check itself.

   ```sh
   gh run list --commit <head> --workflow ci.yml --limit 1  # names the newest run of CI on the head
   gh run watch <run> --interval 30  # ends when that run has ended, and waits for no other workflow
   gh pr checks <number> --json name,bucket --jq '.[] | select(.name == "ci-ok") | .bucket'  # `pass`, once `ci-ok` has ended well
   ```

   The first line prints nothing until the run exists: ask again. Where the last line prints nothing, or `pending`, wait again. [The section below](#when-ci-ok-is-red) says what follows `fail`.
9. **Land it,** from a clean checkout of `main` as GitHub has it: on the branch `main`, pulled, or in any worktree, detached at it.

   ```sh
   git fetch origin main
   git switch --detach FETCH_HEAD
   cargo xtask land <number> --check  # judges, and merges nothing
   cargo xtask land <number>  # judges again, and merges by squash at the head that it judged
   ```

   `--check` judges in three stages, and stops at the first that refuses: run it again after each thing that you mend. [The section on refusals](#when-land-refuses) says where each leads.
10. **See it on `main`.** `land` prints the head that it merged at, and the commit that the merge made. `git fetch origin`, and `git log -1 origin/main` shows that commit: its first line is the title, with the pull request's number.
11. **Report,** as [the last section but one](#the-report) says.

## When `ci-ok` is red

1. **Read the run before you touch the code:** `gh run list --commit <head> --workflow ci.yml` names it, and `gh run view <run> --log-failed` prints what failed.
2. **The change caused it:** mend the cause, verify, commit and push. The head has moved, so it owes its read and its record again, and then the wait.
3. **Something outside the change caused it,** such as a runner that was lost or a download that failed: run the failed jobs once more, with `gh run rerun <run> --failed`, and say so in the report.
4. **The same test fails a second time:** it is a fault to report, with its name and both runs, and never one to run again until it passes.

## When `land` refuses

Each refusal is one line that opens with `[LAND-001]` and ends with its fix: do what the line says, and run `cargo xtask land <number> --check` again. No option weakens a refusal. Where a fix leads back into this file:

| The refusal | Go to |
|---|---|
| the checkout is not `main` as GitHub has it, or holds changes | step 9 |
| an account that is no owner and no member opened it | the report: it waits for the maintainer |
| it is a draft, or is not open against `main` | step 5 |
| a section of the template is empty | step 5 |
| its head has fewer records than it owes | step 6 |
| `ci-ok` did not pass on the head, or has not ended | step 8 |
| it is behind `main` | step 3, then the push and the wait: `land` judges no record until the branch holds `main`'s tip, and then counts those that [`REVIEW.md`](../../../REVIEW.md#the-record-of-a-review) says count for the new head |
| a thread is not resolved | [`triaging-review`](../triaging-review/SKILL.md): answer it, and see there whose hand resolves it |
| GitHub says that it does not merge now | the line names GitHub's word for why, and the move |

A run that exits 2 refused nothing: `gh` failed, or a list could not be read whole. Its line says which, and what to do.

## What a session never does

| Never | Held by |
|---|---|
| push to `main`, or force a push | the guard of a session that is started here; the rules that guard `main`, which `GOVERNANCE.md` lists |
| skip a hook of git, or point git away from the repository's hooks | the guard |
| merge by `gh pr merge` or by GitHub's API | the guard: `land` is the one way |
| approve a review | the guard; `GOVERNANCE.md` says that an agent approves none |
| write the record of a change that it wrote | review: `land` does not see who wrote a record |
| edit a file of a held path where it can ask nobody | the guard: the hub of [`tools/`](../../../tools/AGENTS.md) says what a held path is |

The guard stops a slip, and is no wall: it reads the line that the session is about to run, and not what a script that the line starts does. `cargo xtask explain HOOK-001` says what it does not see. A session that is started in another repository and works here has none of these hooks.

## The report

End the task with these, one line each:

- the pull request, its head, and where it stands: landed, with the commit on `main`; waiting, and for what; or left to the maintainer, and why;
- the reads: who read, at which commit, and each finding declined or deferred with its reason, as [`triaging-review`](../triaging-review/SKILL.md) says;
- what you ran, and what each printed;
- each job that you ran again, and why its failure was not the change's;
- what a person must do or read: a refusal that is a person's to lift, a thread that is open, a test that failed twice.

## What holds this

`cargo xtask land` holds what LAND-001 states, and its tests are in [`tools/xtask/tests/xtask/land/`](../../../tools/xtask/tests/xtask/land/mod.rs). The guard and git's hook hold what HOOK-001 states, and `ci-ok` what CI-001 states. `cargo xtask explain` with each id says what it does not see. The order of these steps, the question of whose account you push as, and the wait are held by review: by the one who follows them.
