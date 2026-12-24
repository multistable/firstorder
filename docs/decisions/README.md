# Records of decisions

A record says why a thing is the way it is: what forced a decision, what was decided, what was weighed and refused, and what it costs. The hubs, which are each folder's `AGENTS.md`, the skills and the specification say what holds now. A record says why, once, as of the day it was decided.

## When a decision gets a record

A decision gets a record when a later reader will ask why, and no rule's own reason answers them:

- a row, a context or a layer is added to `crates/map.toml`, taken out of it, or given another place in its order;
- a published shape breaks, or a word of the specification changes its meaning or its owner;
- an outside system gets the first crate that names its driver, or a dependency is taken for which the policy of `deny.toml` had to change;
- a rule that every file is held to is added, dropped or loosened;
- a design that the code invites was weighed and refused, so that it is not proposed again.

A rule's reason in one clause stays beside the rule, in its hub. A record is for the reason that needs its alternatives.

## Its name and its form

A record is one Markdown file of this folder, named for the day it was proposed and for what it decides: `<year>-<month>-<day>-<slug>.md`, the date in digits and the slug a few words in small letters, joined by `-`. The day that it merges is not known when the file is named.

```markdown
# <The decision, as one sentence in the present tense>

Status: <accepted | replaced by the later record's file | narrowed by the later record's file>

## Context

What forced a decision: the facts, each with where it can be checked: in this repository, or in a library's published source by its name, version and file.

## Decision

What is decided, in the present tense, exact enough that a change can be held to it.

## Alternatives

Each design that was weighed and refused, and why.

## Consequences

What it costs, what it makes harder, and what holds it: a rule's id, a test, or review.
```

- **The title is the decision itself,** so that a list of this folder reads as a list of what was decided.
- **A record names what it reverses.** One that replaces or narrows an earlier record says which, under Context, and the earlier one's status names it in the same change.
- **A status is one of three:** accepted, replaced by a later record, or narrowed by one. Each of the last two names that record's file. No record on `main` is only proposed.
- **An accepted record's decision does not change.** Its text changes in its status, in a path that a recorded rename moved, and where a sentence that said what was built now points to the page that says it. A decision that no longer holds gets a new record, and the old one stays, so that the reasoning of its day can still be read.
- **A record cites only what is in this repository, but for a fact of a library from outside,** cited by that library's name, version and file and said to be outside. A published version does not change, so every citation still resolves.
- **A record is the home of no rule.** The change that accepts it writes the rule into the hub or the page that owns it, and the record points there.
- **A decision record says the decision and its reasons, and nothing of what is built today.** The specification's pages say what is built, and a record points to its page.
- **A record may come before the change that builds its decision.** The change that builds the decision, and not the one that accepts the record, writes the rule into the page that the record points to, and points to the record.

## Who accepts one

A record is proposed by its pull request: the one that makes the change it explains, or one of its own before that change. It is accepted when that pull request merges, so its status says accepted from its first commit. [`GOVERNANCE.md`](../../GOVERNANCE.md) says who decides what.

No check reads this folder: the form is held by review.
