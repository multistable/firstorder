What the work is, and what people decided about it.

The context `board`, in five crates, `firstorder-board-<folder>`: `domain/`, its rules; `ports/`, its store's port and suite; `infrastructure/`, its store on Postgres; `application/`, its use cases; and `api/`, its endpoints over HTTP, which `serve` mounts. This hub speaks for each. Its port, `Store`, is earned by reason 2 of [`ports-as-one-value.md`](../../../.agents/patterns/ports-as-one-value.md): a second store [is planned](../../../docs/decisions/2026-12-21-a-store-on-one-file.md). Its words and laws are its page's: [`docs/spec/board.md`](../../../docs/spec/board.md).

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

## Commands

```sh
cargo test -p firstorder-board-domain  # its tests
cargo xtask verify --member crates  # the store's too, on a Postgres it starts
# The Postgres tests alone (server: `../../utils/AGENTS.md`):
FIRSTORDER_TEST_POSTGRES_URL=<its address> cargo nextest run -p firstorder-board-infrastructure -p firstorder-board-application
# The descriptions, as `cargo xtask explain queries` says:
cargo clean --package firstorder-board-infrastructure
SQLX_OFFLINE=false SQLX_OFFLINE_DIR=crates/contexts/board/infrastructure/.sqlx DATABASE_URL=<its address> cargo check --package firstorder-board-infrastructure --all-targets
```
