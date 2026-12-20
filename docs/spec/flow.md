# flow

What happens next to a piece of work. flow is a core context, and the topmost of [the four](contexts.md#3-the-order): it may use landing, board and access.

## Language

Owns:

- **run**: what the program keeps of one card's progress, worked out from what the log holds of the card: its sessions, the turn in flight, what was spent and when the card is next due.
- **session**: an agent's conversation on a card, of one kind, which goes on from turn to turn.
- **turn**: one stretch of an agent's work in a session, which the program starts, and which ends with a result, a stop, a loss or its time running out.
- **attempt**: one try at a turn, with a token and a spend of its own.
- **step**: the one thing decided next for a card, from a closed set: begin a turn, stop one, ask a person, move the card, hand it to a person, remind, land, close, or wait until a time.
- **effect (an act owed outside)**: one act that the program owes the outside world, such as starting a turn or merging a pull.
- **slot**: room for one running turn of a kind of session.
- **line**: the cards that wait for a slot, in their order.
- **budget**: what may be spent, by one card and by the whole install. An install is one running set-up of the program, with its own policy.
- **reminder**: a wake at a set time: one that a session asked for, or one owed because a person or a session has been quiet past its time.
- **driver (of the engine)**: what wakes flow for a card that is due. The engine is flow at work: what takes a card from one step to the next.
- **extension**: a separate program that follows the feed and acts through the same commands as everyone: it creates cards and adds what it knows. It sets no check yet: the checks that it runs arrive with the kit that extensions are written with, as board's page says.
- **hold**: a tag's effect that stops turns, writes or landing on its card.
- **runner (of a tag)**: a tag's effect on how its card's turns run: the model and the one to fall back on, how hard it works, how many steps a turn may take, whether it is the fake model, and what the turns run as in the cloud.
- **working day**: a day of the policy's working week, in its time zone. A person's quiet is counted in working days for a reminder, and a session's in hours.

Reads from below: from landing, pull, change and verdict; from board, card, tag, effect (of a tag), check, stage, move, ask, holder, log, feed and policy; from access, actor, token and kind (of session). Each keeps its owner's sense, and reaches flow in the published language.

Translates at: its infrastructure layer, where a turn is run: what the system that runs a turn reports of it becomes a turn's state.

Never says: lane, for the line or for anything else; ledger, for the log; driver alone, since the map has a driver of its own.

## Laws

A law is a statement of this page that code keeps and a named test holds. It enters the page in the change that brings both. This page states none.
