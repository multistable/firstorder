---
name: triaging-review
description: "Give every finding of a review one verdict (fix, decline with a reason, or defer with where it goes), answer each thread, and see that the record of the review counts for the head that lands: how a read is started, what the reader is given, what follows a fix, and whose hand resolves a thread. Use when a change is ready to be read, when a review's findings arrive, when a person has commented, or when asked to address the review, answer the review comments or triage the findings. It never merges."
---

# Triaging review

Someone reads your change, and it is not you. You own the verdict on every finding, and the reader owns nothing but the evidence. Where a read stands among the steps from a finished change to `main` is [`shipping`](../shipping/SKILL.md)'s.

The review standard is [`REVIEW.md`](../../../REVIEW.md): what a review reads, what counts as a finding, the two severities, what is out of scope, the questions on every pull request, and the record of a review. Read it once before you triage. Whether a person must read a change, and who merges it, are `REVIEW.md`'s and [`GOVERNANCE.md`](../../../GOVERNANCE.md)'s to say.

A reader that is asked to find faults usually finds some, even where the work is sound, so mending every finding builds what nobody asked for. Equally, a finding that you dismiss is one that nobody else checks. So each finding gets exactly one verdict, written down.

## The verdicts

| Verdict | When | What you do |
|---|---|---|
| **Fix** | it names an input or a state that goes wrong, inside this pull request's task | mend it in a commit of its own, so that the answer can cite the commit |
| **Decline** | it names no input; a check already holds it; it runs against a rule of a hub or a skill; or it is wrong about the code | say which, in one or two sentences of fact, and cite the line or the rule that shows it |
| **Defer** | it is real, and outside this pull request's task | open an issue, and cite it |

What `REVIEW.md` lists as out of scope declines a finding by itself. It also says what a High finding owes before the change merges.

Write each answer for someone who was not here: what changed, or why not. No thanks and no praise: the answer is the record of why the code is the way it is.

## Starting a read

1. **Verify, then commit,** so that the read is of one commit: a record speaks for that commit, and for a later head only where `REVIEW.md` says that it counts.
2. **Start the reader fresh:** a session or a subagent that wrote none of the change. Give it the change, by the pull request's number or by the branch and its base, and `REVIEW.md`, which the card [`review.md`](../../../.claude/rules/review.md) points it at. Give it none of your conclusions: not what you think is right, and not what you expect it to find.
3. **Wait for it,** and change nothing of the branch while it reads.
4. **The reader says what it found** in the pull request's conversation, by `gh pr comment`, or to you where no pull request is open yet.
5. **Give each finding its verdict,** as above, and mend what you fix. Never let a reader apply its own findings: that applies every one of them unjudged.
6. **The reader leaves the record,** in the form that [`REVIEW.md`](../../../REVIEW.md#the-record-of-a-review) gives, once it accepts the change at its head. The record is the reader's words: the reader posts it, or whoever lands the change posts it as the reader wrote it. Whoever wrote a change never words its record.

   ```sh
   gh pr comment <number> --body-file <file>  # a finding, or the record, as the reader wrote it
   ```

A change that owes two records, as `REVIEW.md` says of a held path, gets two readers, each started this way, and each reads the change as `REVIEW.md` says.

## After a fix

- **Run `cargo xtask verify` after the fixes,** then commit and push them.
- **A fix moves the head, and the record names one commit.** The reader of the earlier commit reads the remainder of the new head beside it, which `cargo xtask remainder <read> <head>` prints, and a new comment names the new head, as `REVIEW.md` says.
- **Answer before you ask again.** Say of each finding what was done, where the reader said it, so that the next read starts from the verdicts.

## The threads

`cargo xtask land` lands no pull request that has a thread which is not resolved. Nothing tells you that a thread was opened, so read them each time you come back to the pull request, all pages:

```sh
gh api graphql --paginate -F owner='{owner}' -F repo='{repo}' -F pr=<number> -f query='
query($owner: String!, $repo: String!, $pr: Int!, $endCursor: String) {
  repository(owner: $owner, name: $repo) { pullRequest(number: $pr) {
    reviewThreads(first: 100, after: $endCursor) {
      pageInfo { hasNextPage endCursor }
      nodes { id isResolved isOutdated path line
        comments(first: 50) { nodes { author { login } body } } }
    } } } }'
```

Each thread has its `id`, which the answer and the resolving below take, its `path` and `line`, and its comments: the first is the finding to judge. Every thread that is not resolved gets a verdict, the outdated ones too: an outdated thread means only that its line moved. Read the code as it stands at that path before you decide.

Answer on the thread itself. Write the answer to a file first, and pass it with `-F b=@<file>`: an answer that is quoted in the line breaks at its first apostrophe or backtick.

```sh
gh api graphql -f query='mutation($t: ID!, $b: String!) {
  addPullRequestReviewThreadReply(input: {pullRequestReviewThreadId: $t, body: $b}) { comment { id } } }' \
  -f t=<thread> -F b=@<file>
```

- **Fixed:** `Fixed in <commit>: <what changed>`, once the fix is pushed.
- **Declined:** `Not changing: <reason>`.
- **Deferred:** `Deferred to <issue>: <why it is outside the task>`.

**Whose hand resolves a thread.** A person's thread is that person's to resolve: answer it, never resolve it, and report that the pull request waits for them. A thread that a reader of your own kind opened, you resolve once the fix or the decline is in, by its id:

```sh
gh api graphql -f query='mutation($t: ID!) {
  resolveReviewThread(input: {threadId: $t}) { thread { isResolved } } }' -f t=<thread>
```

Every agent posts from one account, so a thread's `login` does not tell an agent's from the maintainer's own. A reader's thread is one that the reader names as its own when it reports; treat any other as a person's. Resolve only the thread that you have just answered, never several at once, and never one to get it out of the way.

## Recurrence

When the same kind of finding comes back across pull requests, it belongs in a rule, and not in another answer. Say so in your report, and propose the cheapest thing that lasts: a rule of the tool with its planted fault, as the hub of [`tools/`](../../../tools/AGENTS.md) says; a test; or a line under what is out of scope in `REVIEW.md`, for a finding that keeps being reported and is none. You propose, and a person decides: `REVIEW.md` and the tool are held paths.

## The report

Add to what you report at the end of the task, one line each:

- the reads: who read, at which commit, and the findings fixed, declined (with reasons) and deferred (with the issue);
- the threads, where any: each verdict, and whose each open one is;
- what a person must read: a thread that waits for them, and any High finding that you declined, with its reason.

## What holds this

`REVIEW.md` is the one home of the standard and of the record's form. `cargo xtask land` counts the records that `REVIEW.md` says count for the head, and refuses a pull request with a thread that is not resolved: LAND-001, and `cargo xtask explain LAND-001` says what it does not see, who wrote a record among it. The guard of a session that is started here refuses an approving review. Every other rule above is held by review: by the one who follows it.
