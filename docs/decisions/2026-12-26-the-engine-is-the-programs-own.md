# The engine is the program's own, and an outside workflow engine may later perform acts owed outside, and nothing else

Status: accepted

## Context

This narrows [`2026-12-23-postgres-is-the-one-store-on-every-machine.md`](2026-12-23-postgres-is-the-one-store-on-every-machine.md) in one sentence: that a durable-execution engine would stand behind the trait `Engine`. Postgres stays the one store, and the engine still keeps its state there alone. What changes is where an outside engine could join: never behind what moves a card.

- **The program has an engine.** [`docs/spec/flow.md`](../spec/flow.md) states it. The next step of a card is a function of what the log holds of it, its situation and the time (law 12). The engine takes that step in one unit of the store, so that the lines that it writes and the card's next due time are kept or lost together (law 16). It follows the log in one unit too, so that no line is passed over (law 15). One engine at a time has the lease, and a unit fenced for a lease keeps nothing once another engine claimed a later one (law 13).
- **It performs no act outside.** The page has the word, **effect (an act owed outside)**, such as merging a pull. The engine reads the state of pulls at the forge (law 18), and changes nothing there. A row that keeps an act owed outside, and a function that performs one, are designed and not built. So are the rows of a pool's claims, and the inbox, where what arrives from outside is to be kept until the engine acts on it.
- **An outside workflow engine does part of the same work.** Temporal is the one that was weighed. What is said of it here is outside this repository, from its server 1.33.0 and from its documentation at commit 1fbe8730129c7f8f7b46c93de39cb1f85cbcd442.
  - It stores a history of events for each workflow, and makes the workflow's state again by replaying it. So the code of a workflow must be deterministic (server, [`docs/architecture/README.md`](https://github.com/temporalio/temporal/blob/v1.33.0/docs/architecture/README.md)).
  - An activity is one call that it can retry. With retries, it is seen to complete once and may run more than once, so a repeat must be safe (documentation, [`docs/encyclopedia/activities/activity-definition.mdx`](https://github.com/temporalio/documentation/blob/1fbe8730129c7f8f7b46c93de39cb1f85cbcd442/docs/encyclopedia/activities/activity-definition.mdx)).
  - A standalone activity is such a call with no workflow around it (documentation, [`docs/encyclopedia/activities/standalone-activity.mdx`](https://github.com/temporalio/documentation/blob/1fbe8730129c7f8f7b46c93de39cb1f85cbcd442/docs/encyclopedia/activities/standalone-activity.mdx)).
  - A small one that a team hosts itself is a server, a PostgreSQL database and a web UI. Its timers do not fire while that server is down, and its development server is for development and testing only (documentation, [`docs/production-deployment/self-hosted-guide/small-deployment.mdx`](https://github.com/temporalio/documentation/blob/1fbe8730129c7f8f7b46c93de39cb1f85cbcd442/docs/production-deployment/self-hosted-guide/small-deployment.mdx)).

## Decision

- **The engine is the program's own.** The log is written in one unit with the state that it changes, the decisions are pure, and the engine advances each card and holds its lease in the program's own database.
- **Four things never move to an outside workflow engine:** a card's progress, a pool's claims, the inbox and the engine's lease. Each has to be kept or lost with the program's own rows.
- **An act owed outside is a row,** written in the unit that decides it. One function performs it by its id. The function is safe to call twice. It alone counts the tries and sets when the next may begin, and it answers that nothing more is owed, or when to come back.
- **A try is held by its row, and not by the engine's lease.** The lease decides which engine looks for the acts that are due and starts performing them. So a caller that has no lease can run the same function.
- **The program's own loop calls that function.** An outside workflow engine may become a second caller of it, for a workload that asks for one. The program still writes the row, and its loop still finds what is due and hands over the row's id. The row stays the truth: if the outside engine lost all that it holds, every act not yet done would still be owed.
- **Each context keeps the rows and the function of its own acts.** They share this rule, and no table, trait or crate. A webhook's send is such a row, as [`2026-12-23-public-events-are-a-projection-of-the-log.md`](2026-12-23-public-events-are-a-projection-of-the-log.md) decides it.
- **Nothing is built for a second caller now:** no trait for a driver (of the engine), no port, no crate and no setting. It is added when a workload asks for it, and it then takes:
  1. a caller for that workload, in the crates that own it;
  2. a worker process, with a login to the database and the keys that the act needs: for an act at the forge, that is the key that [`2026-12-23-two-planes-and-work-pulled-by-a-pool.md`](2026-12-23-two-planes-and-work-pulled-by-a-pool.md) gives to the engine alone, so a later record would first have to narrow that one;
  3. a start in the program's loop, bounded, which rests while the outside engine is away;
  4. a time on the row that keeps an act handed over out of the loop's look until a worker should have begun it;
  5. for an act at the forge, the forge's rest (law 18), which the loop keeps in memory, shared with the worker or kept from it;
  6. a timeout at the outside engine for each time limit that an act has;
  7. the outside engine's client in [`deny.toml`](../../deny.toml), with what it brings weighed;
  8. the function's own tests, all of them, passed through the new caller;
  9. an alert that no worker takes the calls.

## Alternatives

- **Every card as a workflow of an outside engine.** Refused. The log is the record of work, and the outside engine would keep its own history of the same card in another store. No commit covers both, so there would always be a moment when one knows of a step and the other does not. The log, what follows it and the due times would all have to stay, with the outside engine added to them. A workflow's code would also have to agree with the history of every card in flight each time that a release changes it, where the program's engine folds the log again by its own rules. And every deployment would run a second service, the whole program on one machine too.
- **A general interface for a driver (of the engine), built now, with the program's loop and an outside engine behind it.** Refused. Nobody runs the second, so a guess would shape the interface, and two implementations would be kept in step for nobody. What an act needs is one function, and a second caller of a function needs no interface. One interface over every kind of background work would be the general workflow engine that the [charter](../charter.md#what-firstorder-is-not) says firstorder is not.
- **An outside engine for the acts owed outside, from the first day.** Refused, and it was the closest of the three: one retried call with no workflow around it is what such an act needs. But the row must be written all the same, since the outside engine's store is not in the unit that decides the act, and the act must be safe to repeat all the same. The whole program on one machine, which Temporal's development server is not meant for, would need the program's own loop in any case. So the outside engine would be a second way to do what the first already has to, before any act is built.

## Consequences

- **The program carries what an outside engine would have brought.** It needs retries of its own for each act; a proof of its own, by killing and freezing the engine, that no step is lost and no act owed is forgotten; and a view of its own of the engine, for whoever runs it. The three are designed and not built: today a card that failed is tried again at the next beat, and each failure is a log line (law 17).
- Nobody outside knows this engine, so whoever runs or changes it learns it from this repository.
- A team that already runs a workflow engine cannot put the program's cards on it. Until a second caller exists, it cannot put the acts there either.
- Each act has to state what makes a repeat of it safe, since neither engine can promise that an outside act happens once.
- A second caller is a change of several parts, as the list says, and not a setting.
- The line of `deny.toml` for Temporal's SDK stays, and lists no crate, so every crate that names it is refused: MAP-006.
- Held today, for the engine, by laws 12, 13, 15 and 16 of flow's page and the tests that each names. Held by review, for the row, the one function, and a second caller, an interface or a workflow for each card that is proposed before a workload asks. The change that builds the first act writes its rule on that page, with its tests.
- Its home is flow's page, [`docs/spec/flow.md`](../spec/flow.md).
