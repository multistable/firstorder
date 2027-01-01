What happens next to a piece of work.

The context `flow`, which holds six crates today: `api/`, the making of a pool over `PoolMaker`, the endpoints of its runner over `PoolCalls`, those of a turn host over `TurnCalls` and the one that says why a card waits over `CardCalls`, which `serve` mounts beside the board's, each of which reads a request and answers it by the crate [`http`](../../http/src/lib.rs), as every endpoint does, in the package `firstorder-flow-api`, whose tests stand in the host's, in `tests/engine/endpoints.rs` and `tests/firstorder/endpoints/`, since they ask over HTTP; `domain/`, its rules, in the package `firstorder-flow-domain`; `ports/`, its store as a port and its suite, in `firstorder-flow-ports`; `infrastructure/`, its store on Postgres, in `firstorder-flow-infrastructure`; `application/`, the flow's use cases: the engine's, which the trait `Engine` offers as one value, the cell's, which gives another, `InOrganisation`, for each organisation, those of an organisation's making, its pools, its pause, its turns' attempts and the claims of its pools, which neither offers, and the four calls of a pool answered whole over them, and whose token a call shows, ours or one that the pool's issuer signed, which it asks of access's use cases, which `PoolCalls` offers as a third, and a pool made for a caller whom access's check lets make it, which `PoolMaker` offers as a fourth, and what a turn host asks for its attempt, its card, which is asked of board's use case, and told only where the store says after it that the attempt is live, and a command that its turn sends, which board's use case takes as it takes a person's, once the store said that the attempt is live, and what the turn host tells of the attempt, live or not, which `TurnCalls` offers as a fifth, and why a card waits, told to whoever reads the card, which `CardCalls` offers as a sixth, in `firstorder-flow-application`; and `processes/`, the engine's loop over them, in `firstorder-flow-processes`, whose tests give it a stand-in and no database. This hub speaks for each. The use cases' tests stand in the host's, a test target of their own (`crates/hosts/firstorder/tests/engine/`), and an organisation's making's among the built program's (`crates/hosts/firstorder/tests/firstorder/organisations/`), since they run over the board's store, the flow's and access's on one database, and a test of `application/` may take its own context's store alone; five stand beside what they test, in `application/src/advance/tests.rs`, `application/src/follow/tests.rs`, `application/src/failure/tests.rs`, `application/src/perform/pulls/tests.rs` and `application/src/attempt/unhidden/tests.rs`, for what no test through a store shows: the answer for what a card's lock read, and which of a card's tags hold its turns; lines that name no card, or are of a newer program's kind, among a card's own, which make no card due, and the two kinds that pause an organisation and resume it; which failures may pass; when the forge's rest ends after each failure of its own; and that a turn host is answered no hidden text, in a field of whatever name and depth. Its seven ports are its store's, which the map earns: [`ports-as-one-value.md`](../../../.agents/patterns/ports-as-one-value.md): `Store`, of one organisation, which writes in a unit of the board's store, `Cell`, its cell's side, bound to no organisation, each of whose calls is a unit of its own, but a renewal, which is two, `Pools`, of one organisation's pools, its pause and what each pool claims, `Attempts`, of its turns' attempts, `Effects`, of what it owes outside, `TurnHosts`, of the one attempt that a turn host runs, and `Readers`, of what the store alone knows of a card for whoever asks why it waits, the last five of which take a unit of the board's store too. `Organisations`, in `application/`, is a trait of the application's own, by which the engine is given its parts in one organisation: the host implements it, since the host alone names every context's store. `Means`, there too, is a port of the outside world: a second that passes, or the program's stop where that comes first, which a `claim` takes as it waits, and bytes at random, which the making of a pool takes for the pool's token. `Signatures`, wire's, is another: the host's keys, which sign each attempt token that a `claim` hands out or the answer to a report gives, and by which `attempt_of` knows the one that a turn host shows; the engine's parts take keys of their own, which sign each offer's work order and which the front never holds. A test hands its own of both. What flow does, in its words and its laws, is its page's: [`docs/spec/flow.md`](../../../docs/spec/flow.md). This hub says where the code of it stands.

## Rules

- **A law enters the page with the test that holds it, and the code keeps no rule that the page does not state,** so that the page is flow as it runs. Held by review.
- **The run is folded from the log alone; each match that reads a line (of the log), for what it says to the run and whether it is news, names every kind, and a turn's line (of the log) is matched by the turn's state first,** so that a kind added to the log stops the build until the run says what that kind does to it. Held by SUM-001.
- **Each query of the store is built against its description in `infrastructure/.sqlx/`, written again when a query or a migration changes,** so that no build needs a database. Held by the offline build (`.cargo/config.toml`) and the check `queries`.
- **The step reads its card through its run and its situation alone,** so that flow keeps no copy of a fact that board says but two, both for law 26, since it reads a line and not a card: the card's reporter and its owner, which the run folds as board's law 13 says; and the reading of a move as a no, which `declines` restates from board's table of yes and no. Whether a platform's move stands, and where it goes, is board's offer, which the situation carries and the engine sends as offered; which owed move a line takes the place of, one of a decision's lines or one of a pull's, is flow's reading of the lines. A change to board's table of yes and no, or to whom board's law 13 makes a card's owner, changes law 26 with it. What the store alone keeps of the card's attempts is judged apart, by `judge_step`. Held by the signature of `judge`, and, for which of the card's tags hold its turns, which no test through a store shows, by a test in `application/src/advance/tests.rs`.
- **The table of the effects takes no column but an id, a number or a time, for good; what a kind of effect needs beside them stands in a table of that kind's own, whose row rule no database role reads across organisations,** since the platform's role reads the effects' table across them. Held by review.

## Map

<!-- begin generated map -->
- [`api/`](api/): what callers come in by. It adapts a transport, and never decides.
- [`application/`](application/): the use cases: they apply what the domain decides, and talk to ports.
- [`domain/`](domain/): the pure core: no clock, no network, no file and no randomness.
- [`infrastructure/`](infrastructure/): the adapters: they implement the ports, and speak to outside systems.
- [`ports/`](ports/): the traits that the layers above call and infrastructure implements.
- [`processes/`](processes/): long coordination that keeps state.
<!-- end generated map -->

## Language

Owns: no word.

Reads from flow's page: every word that flow uses, situation (`Situation`) among them, as [`docs/spec/flow.md`](../../../docs/spec/flow.md) states it or reads it from below; each keeps the page's sense. `wire`'s `Listing` and `Listed` are another sense, the command line's **listing (of commands)**, never flow's **listed (of a claim)**.

Never says: what flow's page never says, as its `Never says` lists it.

## Commands

```sh
cargo test --package firstorder-flow-domain  # the crate's tests
cargo test --package firstorder-flow-processes  # the loop's, on its stand-in
cargo xtask verify --member crates  # the store's too, on a Postgres that it starts
# The store's tests alone, then the use cases' (the server: `../../utils/pg/AGENTS.md`):
FIRSTORDER_TEST_POSTGRES_URL=<its address> cargo nextest run --package firstorder-flow-infrastructure
FIRSTORDER_TEST_POSTGRES_URL=<its address> cargo nextest run --package firstorder --test engine
# The descriptions, as `cargo xtask explain queries` says:
cargo clean --package firstorder-flow-infrastructure
SQLX_OFFLINE=false SQLX_OFFLINE_DIR=crates/contexts/flow/infrastructure/.sqlx DATABASE_URL=<its address> cargo check --package firstorder-flow-infrastructure --all-targets
```
