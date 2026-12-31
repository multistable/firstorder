# The front says at `/metrics` since when the oldest work is due, from two more columns of the fleet's row

Status: accepted

## Context

- **An engine that is well by both of its numbers may still be late.** The front says when the engine's lease runs out and how many of its beats failed, one after another. An engine that has more to do than it can do renews its lease, and no beat of it fails, while the cards and the effects that are due wait for longer and longer. To whoever runs the cell it looks like a quiet day. Flow's page states the lease, a beat, a card's due time and an effect, which is an act owed outside: [`docs/spec/flow.md`](../spec/flow.md).
- **This record narrows an earlier one,** [`2026-12-30-the-front-reads-two-columns-of-the-fleets-row-and-says-how-the-engine-stands.md`](2026-12-30-the-front-reads-two-columns-of-the-fleets-row-and-says-how-the-engine-stands.md), in two things: the front reads two more columns of the fleet's row, and `/metrics` answers with four numbers in the place of two. All else of that record stands: the grant by column, the listener of its own, the engine that nothing reaches, the address that asks no token, and the 503 with no number where the database does not answer.
- **What is due is kept by organisation, under the row rule.** The cards' due times and the effects are rows of two tables that each carry an organisation. The platform's database role, as which the engine runs, reads them across organisations. The callers', as which the front runs, reads neither table. Flow's law 33 says what each is granted.

## Decision

- **The callers' database role may read four columns of the fleet's row:** when the engine's lease runs out; how many of the engine's beats have failed, one after another; and, over the whole cell, since when the card that has been due longest is due, and since when the effect that has been due longest is due, each none where nothing is due. The grant is `SELECT` on those four columns by name, and none on the table. So the front writes nothing there and reads no other column.
- **The engine writes the last two each time that it renews its lease,** only once the renewal is kept, and in a transaction of its own. It writes neither where another lease was claimed since. Where that transaction fails, the beat fails, and is told and counted as any failed beat is, and the renewed lease stands.
- **What counts as due is what the engine itself reads as due.** A card that is put off, one that the engine leaves alone and one that waits for an organisation to be resumed are due later or at no time, and do not count. An effect of a kind that the engine's program does not know does not count.
- **The front answers `GET /metrics` with the four.** The third is the gauge `firstorder_engine_oldest_due_card_timestamp_seconds`, and the fourth is the gauge `firstorder_engine_oldest_due_effect_timestamp_seconds`. Each is a time, in seconds since the start of 1970 in UTC, by the database's clock, and never the seconds since. Each has no number where nothing is due.

## Alternatives

- **The front reads the two tables across organisations.** For it: the engine would write nothing more, and each number would be as of the scrape. Refused: the part that the internet reaches would read every due time of every organisation, which flow's law 33 leaves to the platform's database role alone.
- **The front asks each organisation in turn.** For it: no database role would read across organisations. Refused: the front would be granted the read of both tables. It would run a query for each organisation at each scrape, and would have to know every organisation of the cell.
- **A function of the database that runs with its owner's rights answers the two.** For it: the front would be granted the call of the function alone. Refused: such a function passes the row rule by, and flow keeps none, so that its tables hold each organisation's rows apart whatever calls them.
- **The statement that renews the lease writes the two as well.** For it: one statement and one transaction, as the count of the failed beats is written. Refused: a read that is slow, or that fails, would then take the lease with it. Another engine would claim a lease, and each claim begins the count of the failed beats at 0, so the second number would not show it either. To read first and then renew is no better: it would hold back the renewal for as long as the read takes.
- **A failed read of what is due is passed over, and the beat goes on.** For it: a number for whoever watches would never cost a beat. Refused: the engine reads the same tables next, to find which organisations have work, so a database that cannot answer the one seldom answers the other.
- **The engine says how many cards are due.** For it: a count shows how much waits. Refused: it does not say how late the engine is, and a large one is no fault where the engine takes each card up in time.

## Consequences

- **Whoever runs a cell can make an alert of each,** and chooses its bound. Where the engine is well, and does not rest from asking the forge, each time is no further back than about when the beat before began, or there is none.
- **The two show an engine that has more than it can do, and neither of the first two numbers does.** The lease's end moves on, no beat fails, and the oldest work falls further behind the clock from one scrape to the next. How much one beat takes up is for flow's page to say, and not for this record.
- **An organisation whose part of a beat fails each time, and a card that is passed over again and again, leave a time where it was, too.** The engine's log says which organisation, where its part of a beat fails. It says which card was passed over, and whose it is, only where `FIRSTORDER_LOG` asks for the level `info`, which is not the default.
- **They are as the last renewal found them.** A claim leaves them as it found them, until the first renewal of the engine that claimed. Where no engine has the lease they stand still, and the first number shows that. They stand still too, and none of the four numbers shows it, where an engine claims the lease and ends before it renews it, again and again, and where an engine of the release before this one runs, which renews its lease and writes neither.
- **An effect that is due counts while the engine rests from asking the forge,** so the fourth number stands still for as long as that rest lasts, and an alert whose bound is shorter than the rest fires though the engine is well.
- **A read of what is due that keeps failing stops the engine's work.** Each beat fails before it takes up any organisation, the lease stands, and no other engine takes over. The second number shows it.
- **Each renewal costs one more transaction,** which reads, of every organisation, what law 86 of flow's page counts. It takes longer the more due times and effects the cell keeps, and it comes after the renewal, so it holds no lease back unless it outlasts one.
- **What neither time shows:**
  - A line of a log that the engine has not followed yet, and an arrival that it has not taken yet. The card of each is due only once the engine has read it.
  - A card or an effect that fails again and again. Each failure puts it off, so it is due later each time. The engine's log lines say it.
  - How many are due, and whose they are.
- **By this grant, a front that was taken over learns since when one card of the cell and one effect are due, too,** and so how late the engine is, but neither which they are nor whose. In a cell of one organisation they are that organisation's. It can change neither time in the row. It can answer `/metrics` with false numbers, as before.
- **The two names are read outside this repository,** in the rules of each cell's alerts. A later change of a name breaks those rules, and nothing here would show it.
- Its home is flow's page, [`docs/spec/flow.md`](../spec/flow.md): law 86 says what each time counts, law 14 when the engine writes it, and law 33 what each database role may read. Each names what holds it.
