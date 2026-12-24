# A budget stands at every level, from the organisation to a turn, and a turn's cap is enforced in silence

Status: accepted

## Context

- **What is built.** A **budget** is a limit of money over a turn, from five: its card's and its project's, and those of its channel, its board and its organisation, and a turn's **spend** is what it is known to have cost, in whole millionths of a US dollar: [`docs/spec/flow.md`](../spec/flow.md). The run keeps the sum of what a card's turns cost (flow's law 5).
- **Money is spent at more levels than a card.** A team pays for its organisation as a whole, gives each team's board its own money, wants to know what each way in costs, and funds a project as one piece of work.
- **Turns run at once.** Several turns under one level spend at the same time, so a limit that is checked only when a turn begins can be passed by the turns already running.
- **A cap can be enforced where the money is spent,** outside the model and whatever the model believes.
- **Telling a model about its budget changes its work.** A countdown in its context competes with the task, can make it hurry or stop early, and reads to a model like an instruction that someone inserted.

## Decision

- **A budget at six levels:** the organisation (money a month), a board (money a month, under the organisation's), a channel (money a month for the work that came through it, and cards a day), a project (its plan's budget), a card (its spending limit, raised by a person), and a turn (its share, and its time).
- **A turn is given a share before it begins.** At each level above it, the share is what is left there, less what is already promised to turns that have begun and not ended, divided by the number of those turns and one. The smallest of these is the turn's cap, and the line that offers the turn carries it. So what is promised at a level is a fold of the log, and money is never promised twice.
- **Promised out is not at the budget.** Where a level's money is all promised to turns under way, a new turn waits and is judged again later, and nobody is asked. Where what was spent has reached the limit, the program writes that once, and the people who answer for that level are told or asked. A raise of the limit makes the waiting cards due.
- **The cap is enforced in three places,** each catching what the one before cannot: before a turn begins, by its share; in the run, by the caps that the turn's host sets on the agent's run and by the host itself, which stops the agent at the cap even where it cannot reach the control plane; and at the model's vendor, by the organisation's own limit there.
- **The model is told nothing.** No sentence about money is put before it at any point. At the cap the host stops the agent, and saves what was not pushed, so the next session or a person who takes the card loses nothing.
- **Every call to a model is recorded** with the organisation, board, channel, project, card, session, turn and attempt, the model, the tokens by kind and the cost, so that spend can be cut by any of them.

## Alternatives

- **A budget for the card and the install alone,** as first built. Refused: a board's team and a channel's way in each need their own money, and a project is funded as a whole.
- **A limit checked only when a turn begins.** Refused: turns that already run would pass it together.
- **A warning to the model as its money runs out.** Refused: it gives the model a second task, a cap is enforced where the money is spent whatever the model believes. A warning is added only if a team's own numbers show turns cut off in the middle of work that a warning would have saved.
- **A budget for each person, forecasts and contracted prices.** Not built until a team asks.

## Consequences

- A level can be passed only by what its running turns spent and had not yet reported. A host reports at least once a minute, and a lost attempt is charged an allowance for the time since its last report.
- What a turn cost is an estimate made beside the agent until a part of the pool that sees every call to the model counts it. Where an organisation gives a key that reads its usage at the vendor, the two are compared.
- Built: a turn's share of its five budgets, and a lost attempt's allowance, as rules of flow's domain that flow's page states (laws 23 and 24). Not built yet: the budgets kept at each level, the share given to a turn as it is offered, the turn's own level, and the record of each call. The change that brings them writes the levels and how a share is given into flow's page ([`docs/spec/flow.md`](../spec/flow.md)), beside law 23, and points here.
