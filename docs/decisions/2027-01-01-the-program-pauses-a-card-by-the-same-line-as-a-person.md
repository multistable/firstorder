# The program pauses a card by the same line as a person, and a person alone lets it go on

Status: accepted

## Context

- **A card could be stopped by two tags with one hold.** By law 18 of the board's page, as it was until this record, every policy declared `paused` and `quarantined`, and each stopped a card's turns alike. The second was for a card whose work looks wrong, and [`2026-12-31-an-agent-lets-go-on-what-its-person-stopped.md`](2026-12-31-an-agent-lets-go-on-what-its-person-stopped.md) left it a person's own act both ways.
- **No part of the program put the second on a card.** It is the program that is to find that something looks wrong, and the tag was an engineer's alone to set, by an act of their own, since it named no setter: law 18 of the board's page, as it was until this record.
- **The log says already who stopped a card,** through which door and why: [`docs/spec/board.md`](../spec/board.md#laws), law 80.
- **An agent can be talked round** by the words that it reads, and those words stay in its session's conversation.

This narrows the record of 31 December in one place: a quarantine is no act of its own any more. What that record says of a card that the program stopped because something looked wrong stands: a person lets it go on, by an act of their own.

## Decision

- **A card has one stop, its pause,** whoever makes it.
- **The program writes a pause of its own where something looks wrong with a card's work.** It writes the line that a person's pause writes, beside any pause that stands, and says why.
- **An engineer lets such a card go on by an act of their own, and no agent does,** whoever its engineer is.
- **The card's sessions end with that pause,** so that the next turn is never the suspected session's.
- **Every policy declares the tag `paused`, and is asked for no other.**

## Alternatives

- **A tag of its own for what looks wrong,** as before. Refused: it is a second word for one hold, which each reader would have to know.
- **An agent lets such a card go on with its engineer's words.** Refused: an agent that was talked round would bring the words.
- **The suspected session goes on once a person resumes the card.** Refused: what turned it is in its conversation.

## Consequences

- A person who resumes a card lifts every pause of it at once, the program's among them.
- An engineer has no stop of their own any more that an agent on their own laptop cannot lift, and none that ends the card's sessions. A team that wants the first declares a tag of its own, with a hold of turns: no agent on a laptop takes a declared tag off.
- What a team calls `quarantined` in its own policy is that team's own tag, and no rule reads its name.
- The published language loses a state of a card that waits, `quarantined`, and two permissions that no endpoint asked, `card.quarantine` and `card.clear`.
- Its home is the board's page, [`docs/spec/board.md`](../spec/board.md#laws), laws 18, 80 and 100, and the flow's, [`docs/spec/flow.md`](../spec/flow.md#laws), law 53.
