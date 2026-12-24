# Every act of steering is a command with an actor, a pause is a tag, and an organisation's pause stops what runs

Status: accepted

## Context

- **What a person can do to a card today.** The board's commands, each with the callers that may send it: create, edit, move, accept, decline, close, reopen, split, take, hand-back, assign, comment, tag and the rest of its table. Each is kept as a line of the log with its actor: [`docs/spec/board.md`](../spec/board.md).
- **What stops a card's work today.** A tag's effect **hold** stops turns, writes or landing on its card. Flow's table of steps makes stopping the turn the step while a hold of turns stands; no turn runs yet, so none is stopped: [`docs/spec/flow.md`](../spec/flow.md).
- **What waits on a person is a fact.** It stands in that person's list, and no timer reminds them in steps: [`2026-12-20-a-wait-on-a-person-is-a-fact-and-no-timer.md`](2026-12-20-a-wait-on-a-person-is-a-fact-and-no-timer.md).
- **Autonomy needs a way back.** A team that lets the program work alone must be able to see any part of it, re-aim it while it runs, and stop it, from wherever it looks: a screen, the command line, a desk or an agent.
- **A card has an engineer, who answers for how its work is done,** and a reporter who asked for it. Nobody answers for what is wanted: today the engineer does both.

## Decision

- **Every act of steering is a command with an actor,** kept in the log. A screen, the command line and a desk issue the same commands, and there is no side door for a person or for the program. A verb on a screen is the command's own word.
- **The verbs reach every unit.** Comment, stop, pause and resume, take and hand back, answer, accept and decline, brief, assign, close and reopen, restart and raise act on a card. On a project each reaches every card under it, because a project's holds and budget are read whenever one of its cards is judged.
- **A pause is the tag `paused`,** which every policy carries, with a hold of turns: its running turn is stopped, none begins, and nothing lands until it is resumed. `paused` is set by the pause alone, and never by tagging a card with it, so that one act has one word.
- **An organisation's pause stops what runs:** every running turn is stopped, none begins and nothing lands. It is the kill switch, and only an admin uses it. A second switch, the brake, puts every change behind a person's go at once, whatever the policy's classes say.
- **A card and a project have an owner,** who answers for what is wanted and whether the outcome is right, as the engineer answers for how. A question of intent goes to the owner, and a question of how to the engineer. What lets code be changed stays the engineer's and never becomes the owner's: accepting a brief or a plan's revision, raising a budget, signing off a change, which an admin may also give.
- **What waits on a person is one list,** oldest first: the asks put to them and the cards handed to them, each with what its answer would let go on. Every ask carries its options, and a recommendation with its reason where its kind expects one. Until an organisation has a desk, nothing is pushed to anyone.
- **A person's own agent does what its person can, except decide for them.** It takes none of the acts that only a person's own act may take, and changes nothing of the organisation's configuration: among those acts, it does not accept, decline, waive, raise, stop, pause, sign off, redact, set a guarded tag, give a trial's verdict, pass an agent's held words on or answer an acceptance. Access's list of permissions is where the whole list is to be stated. It halts work by taking the card, which makes its person the holder.
- **No new limit on work in process.** It stays bounded by a pool's slots, a plan's milestones and the budgets.

## Alternatives

- **A pause as a command and a state of its own.** Refused: a tag with a hold of turns already does exactly this, so a second mechanism would repeat it.
- **An organisation's pause that lets running turns finish.** Refused: a kill switch that waits for the work it is meant to stop stops nothing in time.
- **A pause of the whole deployment.** Refused: several organisations share one deployment, so each pauses its own.
- **The engineer answering for both what and how.** Refused: it puts questions of intent to the person who answers for the code, and leaves whoever asked without a say in whether the outcome is right.
- **A limit on work in process,** a count of cards at once. Refused: slots, milestones and budgets already bound it, and a further limit would be a guess before a team's numbers ask for one.
- **Approval prompts on each act of an agent,** as the main control. Refused: what must not happen is made impossible by rights and kinds of session, and a person's attention goes where it changes the outcome.

## Consequences

- An agent is to read why a card waits from a closed set of reasons, as a person will on a screen.
- A pause that commits while a card is being judged is seen when the engine next takes up that card, and a line that changes a pause makes every card under it due.
- Not built yet: `stop`, `pause` and `resume`, `restart`, `raise`, the organisation's pause and brake, the owner, the list of what waits, the closed set of reasons why a card waits, and the screen. The change that brings each writes it into the board's page or flow's page, and points here.
