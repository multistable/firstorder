What the work is, and what people decided about it.

The context `board`, which holds three crates today: `domain/`, its rules, in the package `firstorder-board-domain`; `ports/`, its store as a port, with the suite that every store passes behind the feature `suite`, in `firstorder-board-ports`; and `infrastructure/`, its store on Postgres, in `firstorder-board-infrastructure`. This hub speaks for all three. Its one port, `Store`, is earned by the second reason of [`ports-as-one-value.md`](../../../.agents/patterns/ports-as-one-value.md): a second store, on another database, is decided. What the board does, in its words and its laws, is its page's: [`docs/spec/board.md`](../../../docs/spec/board.md). This hub says where the code of it stands.

## Rules

- **A law enters the page with the test that holds it, and the code keeps no rule that the page does not state,** so that the page is the board as it runs. Held by review.
- **The agent's and the platform's tables of moves are data, and every table of moves judges roles alone,** never the names that an install gives its columns, so that two installs move cards alike. Held by the golden file `domain/tests/domain/agent-moves.txt` for the agent's table, and by law 5's test for the platform's; the person's table is law 4's, held by its test.
- **Each query of the store is built against its description in `infrastructure/.sqlx/`, which a change of a query or a migration writes again,** so that a build needs no database, and a query that does not fit the schema that the descriptions were made from stops it. Held by the build, which `SQLX_OFFLINE` in `.cargo/config.toml` keeps from any live database; that the descriptions fit the migrations, by review.
- **A fact that no event folds yet is a field of the card that replay leaves empty,** of a closed type, until an event that sets it is declared, so that a rule may read it today and no event is invented for it. The page lists the fields. Held by review.

## Map

<!-- begin generated map -->
- [`domain/`](domain/): the pure core: no clock, no network, no file and no randomness.
- [`infrastructure/`](infrastructure/): the adapters: they implement the ports, and speak to outside systems.
- [`ports/`](ports/): the traits that the layers above call and infrastructure implements.
<!-- end generated map -->

## Commands

```sh
cargo test --package firstorder-board-domain  # the crate's tests
cargo xtask verify --member crates  # the store's tests too, against the Postgres that `verify` starts
# Each query's description, written again into a cleared `infrastructure/.sqlx/` after a
# query or a migration changes: the migrations run on an empty Postgres of the pin, then
SQLX_OFFLINE=false SQLX_OFFLINE_DIR=crates/contexts/board/infrastructure/.sqlx DATABASE_URL=<its address> cargo check --package firstorder-board-infrastructure
```
