---
name: guides
description: "How a guide is written and kept true in this repository: the kinds of guide and what each is for, the one home of a fact, how a rule is admitted, the form of a hub and the words of a part, what a guide never holds, when a change owes a guide an edit, and how to find room in a hub that is full. Use when you write or change a hub, a skill, a pattern or a rule card, move, rename or delete what a guide names, or read a GUIDE or a WORD finding."
---

# Guides

How a guide is written, and how it is kept true. This file is an index: what a guide is, what to do before you write one, where each part of its form is stated, and each rule in one line with what holds it.

The facts have their homes, and this skill repeats none of them. The root [`AGENTS.md`](../../../AGENTS.md) states the form of a hub and what holds for every guide. [`tools/xtask/guides.toml`](../../../tools/xtask/guides.toml) states every number, the folders that owe a hub and the sections of one. `cargo xtask explain`, with a rule's id, prints what that rule holds, why, what it does not see, and the fix.

## The kinds of guide

| A guide | Where | What it is for |
|---|---|---|
| a hub | an `AGENTS.md`, in the folder of its part | it states the rules and the words of the part that it stands in, and what is run there |
| a skill | a folder of `.agents/skills/`: its index, `SKILL.md`, and its references | it says how to do a kind of work, and points at the hubs for the rules |
| a pattern | a file of `.agents/patterns/` | the long form of a way of building that several rules rest on; or, in [`the-file-to-copy.md`](../../patterns/the-file-to-copy.md), the file to copy where the tree does one thing more than one way |
| a rule card | a file of `.claude/rules/` | it is loaded without being asked for, so it says only what must be read first, and points |

A file is a guide by its place alone. [`crates/AGENTS.md`](../../../crates/AGENTS.md) says when a part gains a hub, and when a layer gains a rule card.

## Before you write a guide

1. **Read the hubs,** from the root down to the folder of the guide. What a hub above states is not said again below it.
2. **Find the one home of what you are about to say.** A rule lives in the hub of the part that owns every file it governs, a word in the `## Language` of its owner, a way of working in a skill. Every other guide points there, and copies nothing.
3. **Write the guide in the change that makes it true,** with the code, so that no commit holds a guide that is false.
4. **Run `cargo xtask gen`,** which writes each hub's first line and its map, **and then `cargo xtask verify --fast`,** which runs the checks of the guides among those that need no test.
5. **Read a finding by its id.** The finding's own line says what is wrong and what to do; `cargo xtask explain` with the id says what the rule holds, and what it leaves to a review.

## How a rule is admitted

**A rule is stated with what holds it, and names nothing that does not,** so that no guide promises what nothing checks.

1. **A rule that the tool holds** is an entry of [`rules.toml`](../../../tools/xtask/rules.toml), with a planted fault that it must refuse: the hub of [`tools/`](../../../tools/AGENTS.md) says so, and [`planted-faults.md`](../writing-tests/references/planted-faults.md) how.
2. **The hub's rule** stands in the hub of the part that owns every file the rule governs: a bold clause that stands alone, its reason after "so that", and what holds it after "Held by".
3. **A skill's step** follows where doing it needs a way of working. The skill gives the rule in one line, with what holds it, and points at the hub.
4. **A rule that no tool can hold and a reader can judge** may be asked of a model as well: its entry states `judged`, with cases of both labels in place of a planted fault, as the hub of [`tools/`](../../../tools/AGENTS.md) says. What a model reports is a lead: review holds the rule still.

Name the rule or the test that fails when the rule is broken, and open the test before you name it. Where nothing fails, write "held by review". Never add a note under a guide's last section, outside its form: nobody looks for a rule there.

Exemplar: in the hub of [`crates/wire/`](../../../crates/wire/AGENTS.md), each rule is a bold clause, then its reason, then the rule or the test that holds it.

Held by GUIDE-001, for a rule id that is no rule of `rules.toml`. Whether what is named does hold the rule is held by review: [`REVIEW.md`](../../../REVIEW.md) counts a false sentence of a guide as a finding.

## The form of a hub

**A hub is two lines that say what its part is, then its sections in one order, each left out where it has nothing to say:** the root hub states the rule, and `guides.toml` the sections.

| Part | How it is written |
|---|---|
| the first line | the part's own line, where a source states one: `cargo xtask gen` writes it, and [`hubs.rs`](../../../tools/xtask/src/checks/guides/hubs.rs) says from what. Change the source, never the line |
| the second line | by hand: where the part stands, and what the first line leaves out |
| `## Rules` | a list, each item one rule in the form above |
| `## Map` | between its two comments, the lines that `cargo xtask gen` writes, one for each place below that states its own line; a line written by hand stands outside them |
| `## Language` | the words of the part, as the next section says |
| `## Commands` | one code block of a shell: what is run in this part, each command with a comment that says what it does |
| `## Pointers` | a list of links to what to read next, each with what it is |

A hub has no title above its first line. Its class sets how many lines and tokens it may hold, and a hub that a change grows ends a margin under them: `guides.toml` gives each number. So a hub that is full needs room before it takes a line, as [the section on room](#finding-room) says.

Held by GUIDE-002 and GUIDE-003. What a section's lines say is held by review.

## The words of a part

**`## Language` states the words of its part in up to four parts, in one order:** Owns, Reads from, Translates at and Never says. The hub of [`docs/`](../../../docs/AGENTS.md) states the rule, and [`a-word.md`](../writing-the-specification/references/a-word.md) says what each part holds and how a word is chosen.

- **What a word means is judged by a reader, never by a list of words:** each context keeps its own sense of a word that another also uses, as [`a-word.md`](../writing-the-specification/references/a-word.md#one-word-two-meanings) says.
- **A context's word enters its page of `docs/spec/` first,** and a word of any other part its hub: [`writing-the-specification`](../writing-the-specification/SKILL.md) is how.
- **A code name in a code span there is the code's,** spelled as the code spells it. A word that names no code is written without the code span.

Exemplar: the hub of [`crates/wire/`](../../../crates/wire/AGENTS.md) owns its words in a list, and the hub of [`crates/cli/cli/`](../../../crates/cli/cli/AGENTS.md) reads some of them from below.

Held by WORD-003 and WORD-002, and by the fifth question of [`REVIEW.md`](../../../REVIEW.md), for a public name with no home.

## What a guide never holds

| A guide never holds | Held by |
|---|---|
| a date, a piece of history, or a promise of what is to be built | review: the root hub says it of a hub, and every other guide is written the same way |
| a rule copied from the guide that owns it | review |
| a link or a path to anything that is not in this repository | GUIDE-001, for a link by a path that leads nowhere or out of the repository; review, for a page by its whole address, which the check does not read, and for a path in a code span |
| a command that its program does not take | GUIDE-008, for a `cargo xtask` or a `firstorder` line in a code span or a code block |
| raw HTML | GUIDE-003 in a hub, but for the two comments of its map; GUIDE-004 in every other guide |
| a `CLAUDE.md` beside a hub | GUIDE-009 |

A guide says what holds now. When a thing happened belongs to its commit's message, and what is still owed to an issue.

## When a change owes a guide an edit

**The guide changes in the change that makes it false,** so that the code and what is said of it are read together.

| The change | It owes | Held by |
|---|---|---|
| deletes, moves or renames a file or a folder | each guide that links it or names it | GUIDE-001, for a link; the first question of [`REVIEW.md`](../../../REVIEW.md), for what a hub above the file states; review, for a path in a code span |
| renames a public name: a crate, a type, a command, a word of a message | each guide that names it, and the `## Language` that states the word, in the same change | WORD-002, for a code name under `## Language`; GUIDE-008, for a command; review, for the rest |
| changes what holds a rule: a rule of the tool, a test, a lint | the rule's "Held by", in its hub and in each skill that gives the rule in one line | GUIDE-001, for an id that is no rule; review, for a test's name |
| changes a command or one of its options | the `## Commands` of the hub that states it, and each guide that quotes it | GUIDE-008 |
| adds, moves or removes a part that states its own line, or changes that line | the generated lines of the hubs around it: run `cargo xtask gen` | GUIDE-003 |
| adds a skill, or changes when one applies | its line of the card [`skills.md`](../../../.claude/rules/skills.md) | review |

## Finding room

**When a hub is full, a rule goes to its one home, and no rule is dropped or cut to fit.** The remedies, in this order:

1. **A rule moves, word for word, to the hub of the part that owns every file it governs.** Find the rule of the full hub that governs the files of one part below it, and no file outside that part. Where that part has no hub, it gains one only as `crates/AGENTS.md` says that a part does, and never because the hub above is full. The hub above then links it: by its map, where the part states its own line, or by a line written by hand.
2. **A rule that a skill or the code's own documentation states in full becomes one line that points at that home.**
3. **Where neither is so, the work stops there, and you report it:** which hub, which rule, and why no part below owns it and no other home states it. A number of `guides.toml` is never raised to fit a rule: the file is under `tools/xtask`, a held path, so a change to it waits for two reads.

Never let a hub's size decide where code lives: code is placed as [`architecture`](../architecture/SKILL.md) says, and its hub follows it.

Held by GUIDE-002, for the size, and by GUIDE-001, for a hub that no hub above links. That a rule which left a hub arrived in another is held by review.

## The rules, each in one line

| Rule | Held by |
|---|---|
| What a guide names is there: a file that it links by a path, a rule id, and each hub from the root's | GUIDE-001 |
| A hub stays within the lines and tokens of its class, and the hubs from the root down to it within theirs | GUIDE-002 |
| A hub has its form, and its first line and its map are as `cargo xtask gen` writes them | GUIDE-003 |
| A skill's front matter names its folder and says what the skill is for; an index, a reference, a pattern and a rule card are within their lines; every reference is linked from its index | GUIDE-004 |
| A command that a guide quotes is one that its program takes | GUIDE-008 |
| No `CLAUDE.md` stands beside a hub | GUIDE-009 |
| A code name under `## Language` is the code's | WORD-002 |
| `## Language` states a part's words in one form | WORD-003 |
| A fact has one home, and every other guide points | review |
| A rule is stated with what holds it | GUIDE-001, for an id; review, for the rest |
| A full hub moves a rule to its one home, and never drops one | review |

## Running the checks

```sh
cargo xtask gen  # writes each hub's first line and its map, and each generated file
cargo xtask guides  # each way in which a guide breaks a rule of guides
cargo xtask verify --fast  # every check that runs no test, those of the guides among them
cargo xtask explain GUIDE-003  # one rule: what it holds, why, what it does not see, and the fix
```

## Pointers

- [`AGENTS.md`](../../../AGENTS.md), the root hub: the form of a hub, the one home of a fact, and what a guide cites
- [`tools/AGENTS.md`](../../../tools/AGENTS.md), the words finding, rule and held path, and how a rule of the tool enters
- [`tools/xtask/guides.toml`](../../../tools/xtask/guides.toml), every number, the folders that owe a hub, and a hub's sections
- [`docs/AGENTS.md`](../../../docs/AGENTS.md), the parts of a `## Language`, and where a context's word enters
- [`REVIEW.md`](../../../REVIEW.md), what a review reports of a guide
- [`architecture`](../architecture/SKILL.md), where the code that a hub describes goes
- [`writing-the-specification`](../writing-the-specification/SKILL.md), how a word is chosen and stated
- [`writing-tests`](../writing-tests/SKILL.md), how a rule's planted fault is made
