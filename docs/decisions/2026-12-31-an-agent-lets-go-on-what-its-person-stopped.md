# A person's own agent stops what its person may, and lets go on only what its person stopped

Status: accepted

## Context

- **An agent on a person's laptop could stop nothing.** [`2026-12-23-steering-is-a-command-and-a-pause-is-a-tag.md`](2026-12-23-steering-is-a-command-and-a-pause-is-a-tag.md) left it one way to halt a card's work, to take the card. That makes its person the card's holder, which says who works the card and not that its work should rest.
- **An agent that works beside its person is often the first to see that work goes wrong.** To stop it costs some time at the most. To let it go on may undo what somebody else stopped for a reason that the agent does not know.
- **An agent can be talked round** by the words that it reads, so what it may let go on has to hold where it is.
- **A card's log says who stopped it.** The line that puts the tag `paused` on a card names its actor and the door that the act came through: [`docs/spec/board.md`](../spec/board.md#laws), law 80.

## Decision

- **An agent works, and it stops things. A person says yes.** A yes is what starts a card's work, lands it, spends more, lets a check go, erases a text, sends words outside the organisation or changes its rules. A person's own agent does all that its person can but give one of these, and brings each to its person.
- **An agent on an engineer's laptop pauses every card that its engineer may,** in that engineer's name, and the line says that it came from a laptop.
- **An agent lets go on what its own person stopped, and nothing else:**

  | What was stopped | May a person's agent let it go on by itself? |
  |---|---|
  | A card, by that person or by an agent of theirs | Yes |
  | A card, by somebody else | No: a person does, by an act of their own |
  | A card, by the program because something looked wrong | No: a person does, by an act of their own |
  | The whole organisation | No: an admin does, by an act of their own |

- **The same holds of handing back a card that was taken, and of reopening one that was closed.**
- **A card has no stop apart from its pause.** A pause ends the turn that runs, so the verb *stop* that the record of 23 December names is not a second one.

This narrows what that record says that a person's agent does not do, and its list of verbs. The rest of it stands, a quarantine among it, which is a person's own act both ways.

## Alternatives

- **An agent stops nothing,** as before. Refused: the one who sees the fault first would wait for somebody to press, while the turn goes on.
- **An agent lets go on whatever its person may let go on.** Refused: an agent that was talked round would undo the very stop that somebody made against it.
- **An agent lets go on whatever an agent stopped,** whoever's it was. Refused: what matters is whose stop it was. Another person's agent acts for that other person.
- **A state of its own for each sort of stop.** Refused: the log says already who stopped a card and through which door, and one function reads it.

## Consequences

- An agent that is refused is told whose the stop is, and that a person lets the card go on from its page.
- A card that stands paused is not split. Its pieces would carry the pause as the splitter's own, and an agent could then let each go on.
- Today the resume of a card keeps the rule, by `lets_go_on` in [`who.rs`](../../crates/contexts/board/domain/src/decide/who.rs), and `an_agent_resumes_what_its_own_person_paused_and_a_person_resumes_every_pause` holds it. Handing back and reopening do not ask it yet, no command has the program pause a card by itself, and an organisation has no pause yet.
- Its home is the board's page, [`docs/spec/board.md`](../spec/board.md#laws).
