# Work has five units, project, card, session, turn and attempt, and the record of work is never a session

Status: accepted

## Context

- **Four units are built words.** A card is the board's; a session, a turn and an attempt are flow's: [`docs/spec/board.md`](../spec/board.md), [`docs/spec/flow.md`](../spec/flow.md). A turn begins in a session of its kind, and an attempt is one try at a turn, with a token and a spend of its own.
- **A card already holds what outlives a session.** Its brief, its comments, its asks, its checks and its log are the board's, and a card has one holder at a time: [`docs/spec/board.md`](../spec/board.md). A session's kind says what it may read and do: [`docs/spec/access.md`](../spec/access.md).
- **Tools for coding agents fall into two families.** In one, the session is the unit: one agent, one branch, one pull request, and nothing durable above it, so a person supervises a few sessions by hand and loses track past that. In the other, a durable item of work is the unit, and a session is one attempt at it, begun from a fresh context and handed what came before through a document.
- **A long-lived session is two things.** It is a workbench that outlives many contexts of its model, and it hands out tasks that each end at one pull request. The workbench has no durable record of its own: what it knows is in a file and in whatever survives each time its context is compacted.
- **Work above a card has no home yet.** A card can be split into pieces (`split`), and each piece names the card that it grew out of in `from`. A body of work with an aim, a living plan and decisions has nowhere to live but outside the program.

## Decision

Work has five units, each the unit of one thing, and nothing else is a unit of work:

| Unit | It is the unit of | It belongs to |
|---|---|---|
| **project** | intent that changes: an aim, a living plan, decisions, milestones, a budget, an owner | a board |
| **card** | commitment and acceptance: one outcome, one owner, one definition of done, one budget. It is the unit of flow | a board, and perhaps a project |
| **session** | an agent's context: one kind, begun fresh from the brief and the last hand-over | exactly one card |
| **turn** | execution: one stretch of work between two waits | a session |
| **attempt** | scheduling: one pod's or one process's try at a turn | a turn |

- **A card's outcome is one of three:** a change (the pull requests that land together, at most one in each repository), an answer, or cards. A pull request is an outcome of a card, and never a unit of work.
- **A card has several sessions over time:** an investigation, then a build, then a review for each read. Sessions that can change code never overlap on one card, and a session never serves two cards.
- **A session is disposable.** Stopping one, losing its pod or starting it afresh loses no fact, because the card holds the brief, the conversation with people, the checks, the hand-over and the log.
- **Above the card there is one construct, the project,** which is itself a card: [`2026-12-23-a-project-is-a-card-whose-work-is-done-by-other-cards.md`](2026-12-23-a-project-is-a-card-whose-work-is-done-by-other-cards.md).
- **Three things group work, and nothing else does.** A plan groups cards under an aim, and makes a project. A tag groups cards by a theme that has no plan. A board groups a team's flow, with its people, policy and budget. There is no group of sessions.
- **No session runs without a card.** Work that is begun on a calendar is a card too.
- **A person's own session,** on their own machine, is no unit of the program's work. It acts on cards through commands, and through it its person may hold a card or a project.

## Alternatives

- **The session as the unit.** Refused: what a session knows is lost with its context, a person can follow only a few at once, and nothing durable records why the work went as it did.
- **A group of sessions above the card.** Refused: it would be a second record of the same work, kept in step with the cards that the sessions serve.
- **A card sized by what an agent can do.** Refused: a card is sized by what a person can review, which is the scarcer thing.
- **A session that coordinates and also builds.** Refused: a session that plans never writes code, so that its plan is judged by others than the builder.
- **A hidden board for turns that serve no card.** Refused: every turn has a card instead, which people can see, read and stop.

## Consequences

- A turn's cost, transcript and outcome always have a card to belong to, and a card's history is complete whichever session did the work.
- Two builds of one card cannot run at once, so work on one card is never merged from two contexts.
- No built word changes. Not built yet: the project, the outcome `cards` and the rule that no session runs without a card. The change that brings each writes it into the board's page or flow's page, and points here.
