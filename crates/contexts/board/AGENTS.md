What the work is, and what people decided about it.

The context `board`, in five crates, `firstorder-board-<folder>`, which the map lists. This hub speaks for each. Its three ports are its store's, which the map earns: [`ports-as-one-value.md`](../../../.agents/patterns/ports-as-one-value.md): `Store`, of one organisation, which [meets reason 3 too](../../../docs/decisions/2026-12-23-postgres-is-the-one-store-on-every-machine.md), `Cell`, its cell's side, bound to no organisation, each of whose two calls is a unit of its own, and `Inbox`, its organisation's inbox, which writes in the store's own units. Its words and laws are its page's: [`docs/spec/board.md`](../../../docs/spec/board.md).

## Rules

- **A law enters the page with the test that holds it, and the code keeps no rule that the page does not state,** so that the page is the board as it runs. Held by review.
- **The agent's and the platform's tables of moves are data, and every table of moves judges roles alone,** never the names that an install gives its columns, so that two installs move cards alike. Held by the golden file `domain/tests/domain/agent-moves.txt` for the agent's table, and by law 5's test for the platform's; the person's table is law 4's, held by its test.
- **Each query of the store is built against its description in `infrastructure/.sqlx/`, written again when a query or a migration changes,** so that no build needs a database. Held by the offline build (`.cargo/config.toml`) and the check `queries`.
- **A fact that no event folds yet is a field of the card that replay leaves empty,** of a closed type, until an event that sets it is declared, so that a rule may read it today and no event is invented for it. The page lists the fields. Held by review.

## Map

<!-- begin generated map -->
- [`api/`](api/): what callers come in by. It adapts a transport, and never decides.
- [`application/`](application/): the use cases: they apply what the domain decides, and talk to ports.
- [`domain/`](domain/): the pure core: no clock, no network, no file and no randomness.
- [`infrastructure/`](infrastructure/): the adapters: they implement the ports, and speak to outside systems.
- [`ports/`](ports/): the traits that the layers above call and infrastructure implements.
<!-- end generated map -->

## Language

Owns:

- **page (of the feed)**: what one request for the feed is answered, as its reader may see it: items, each one line of the log, and last its end, which says why it ended and `after` which line the next begins, and names the page's people.
- **paged (of a line)**: a line of the log as the store's `page` reads it, with the board of its card, by which its readers are decided. `Paged`.
- **readers (of a line)**: who reads it, where not every member does: those who read the board of its card, by the check that a command there is judged by, on an open board and a closed one; or the organisation's administrators; and, of its private words, who wrote them, those who hold `private.read` on that board, and whom they are for, but for the reporters of duplicates. `Readers`.

Reads from board's page: every other word that board uses, card, move, role (of a column), event and a command's card, `Addressed`, among them, as [`docs/spec/board.md`](../../../docs/spec/board.md) states it; each keeps the page's sense.

Never says: what board's page never says, as its `Never says` lists it.

## Commands

```sh
cargo test -p firstorder-board-domain  # its tests
cargo xtask verify --member crates  # the store's too, on a Postgres it starts
# The Postgres tests alone (server: `../../utils/pg/AGENTS.md`):
FIRSTORDER_TEST_POSTGRES_URL=<its address> cargo nextest run -p firstorder-board-infrastructure -p firstorder-board-application
# The descriptions, as `cargo xtask explain queries` says:
cargo clean --package firstorder-board-infrastructure
SQLX_OFFLINE=false SQLX_OFFLINE_DIR=crates/contexts/board/infrastructure/.sqlx DATABASE_URL=<its address> cargo check --package firstorder-board-infrastructure --all-targets
```
