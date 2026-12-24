# A project is a card whose work is done by other cards, under a plan, and it adds one command, the cut

Status: accepted

## Context

- **What a card already has.** Comments, a brief with its revisions and `accept`, asks with their options and a recommendation, checks, a holder, tags whose effects hold its turns or its landing, a spending limit and a log: [`docs/spec/board.md`](../spec/board.md), and the effect **hold** on [`docs/spec/flow.md`](../spec/flow.md).
- **What a split does.** `split` makes all of a card's pieces at once, in the card's own role, each with its type and every one of its tags, and each piece names the card that it grew out of in `from`: law 14 of the board's page, and `Split`, `CardSplit` and `Piece` in [`crates/wire/src/board/card.rs`](../../crates/wire/src/board/card.rs).
- **What a body of work needs.** Work that takes weeks needs an aim, a plan that changes as the work teaches, decisions with the reasons for them, points at which a person judges what was built, and a budget. Its parts become ready one at a time, as what each needs lands, and each part may be of its own type.
- [`2026-12-23-five-units-of-work-and-the-record-is-never-a-session.md`](2026-12-23-five-units-of-work-and-the-record-is-never-a-session.md) makes the project the one unit above the card.

## Decision

A **project** is a card whose type produces cards. Its brief is its **plan**, and the program cuts its pieces into cards one at a time.

- **What a type produces** is one of a closed set: a change, an answer, or cards.
- **A plan is a brief with parts:** an aim; numbered **criteria** of what will be proven, and how each will be known; **pieces**, each with an id that stays across revisions, what it needs, which criteria it proves, how to undo it where it is risky, and a brief once it is ready; **milestones**, each with the pieces that make it due, the criteria to be met by then, and who signs it; what a fresh session must know; what is out of scope; when work halts and a person is asked; what the work has taught; the decisions (of a plan) it rests on; and the budget. A plan with no aim, no criterion, or no sentence on what keeps unfinished work from users is refused.
- **The plan holds intent, and the state is read beside it.** What has landed, what is proven and what was decided are read from the log and shown with the plan, never written into it. So no agent marks its own work done by editing a plan. Landed pieces leave the plan's newest revision and are listed beside it, a line each.
- **A revision of the plan is accepted by an engineer of its board,** as a card's brief is. The program acts on the newest accepted revision alone.
- **The cut is the one new command.** It is the program's, and is sent to the project. It makes one piece's card in the role that waits to start, held as the piece says, by the program or by the project's engineer, on the project's board, with the project's owner, engineer and reporter, and with the piece's own type, brief and tags. It is judged again under the project's lock: the revision is still the newest accepted, the piece is not cut already, and the project is not paused. The cut accepts the card that it makes, because a person accepted the revision that holds the piece's brief. This amends one built law: the program's create never accepts.
- **A piece is cut only once what it needs has landed,** so no card ever waits on another card, and no link between cards is added for it.
- **A project's holds and budget are read, never copied.** When a card that came `from` a project is judged, its project's standing is read in the same unit, without a lock. A line that changes a project's holds makes every card under it due.
- **Decisions are numbered** by an ask's place among its card's asks. An answered ask that a plan cites is a **decision (of a plan)**, and a plan says which earlier decision (of a plan) each one reverses.
- **Who plans follows the holder:** where the program holds the project, a session of the kind `plan`, which never writes code; where a person holds it, that person.
- **A milestone is signed by a person:** its named signer, the owner unless the plan says otherwise. The project's engineer and an admin may also sign it.

## Alternatives

- **A split, used for a project's pieces.** Refused: a split makes every piece at once, in its card's role, with its card's type and tags. A project's pieces become ready one at a time, and each has a type of its own.
- **A link by which one card blocks another.** Refused: a piece is cut only once what it needs has landed, so no card has to wait on another, and the plan is the one place that says what each piece needs.
- **The project's tags copied onto each piece.** Refused: a pause of the project would then have to be copied to a thousand cards and kept in step. It is read instead.
- **Progress kept in the plan.** Refused: a plan that records its own progress lets whoever edits it say that work is done. Progress is read from the log.
- **A coordinator in a chat, with no record above the pull requests.** Refused: the plan, its decisions and its progress would live in a conversation that ends.
- **A project inside a project.** Allowed by the model, since a piece's card may itself produce cards, but not built until one planner has more pieces in flight than it can watch.

## Consequences

- A project's plan stays short, however long it runs: it details the pieces up to its next two milestones, and what lies beyond is a paragraph.
- A project of many pieces is never folded from many logs: a line on a piece's card makes its project due, and the project gains one line of its own for each piece that has moved.
- A project's spend is kept as a running total, which the log rebuilds.
- Not built yet. The change that brings the project writes the cut, the plan's parts and its law into the board's page ([`docs/spec/board.md`](../spec/board.md)), and the kind `plan` into access's page, and each points here.
