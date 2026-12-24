Who is asking, and what they may do.

The context `access`, in four crates, `firstorder-access-<folder>`: `domain/`, its rules: a token, its type and its hash, an address, the owners, the default roles and the relations, and the check of a permission and of a grant's giving, pure, which only it permits; `ports/`, its store's port and suite, and what an organisation is made from; `infrastructure/`, its store on Postgres; and `application/`, its use cases: the first token and a token's bearer. This hub speaks for each. Its port, `Store`, is earned by reason 2 of [`ports-as-one-value.md`](../../../.agents/patterns/ports-as-one-value.md): it writes in a unit of the board's store, for which a second store [is planned](../../../docs/decisions/2026-12-21-a-store-on-one-file.md). Its words and laws are its page's: [`docs/spec/access.md`](../../../docs/spec/access.md).

## Rules

- **A law enters the page with the test that holds it, and the code keeps no rule that the page does not state,** so that the page is access as it runs. Held by review.
- **A token is kept by its hash alone, and no `Debug`, line or row holds its text:** only the file that `serve --first-token` writes does, and no value that the program's step returns holds it. Held by law 1's tests, by `a_tokens_debug_writes_its_type_alone` and `wire`'s `the_debug_of_credentials_writes_the_address_alone`, and by `Token`, which has no `Display`.
- **Whether a token has ended is the database's to say, by its clock:** the process reads none, and a caller compares no time. Held by law 2's tests, and by `clippy.toml`.
- **Each migration grants the callers' database role and the platform's what their store calls need of access's tables, and nothing else, to the names that its run is told, refuses a run that is not told both, and makes no role,** so that the store runs as either and passes no row rule by. Held by `the_database_roles_pass_no_row_rule_by`, `each_database_role_is_granted_what_its_calls_need_and_nothing_else`, `each_database_role_is_refused_what_it_is_not_granted` and `a_run_not_told_both_names_is_refused_and_keeps_nothing`, and by the suite, which holds the store to each clause as the database role that runs it in production.
- **The tokens' column `kind` keeps its first name and holds a token's type,** since [every migration leaves the schema readable by the release before it](../../../docs/decisions/2026-12-21-a-history-of-migrations-may-hold-later-ones.md), and a rename would leave the release before with no column to read. Held by `a_tokens_row_takes_a_types_word_alone`, and by the check `queries`.
- **Each query of the store is built against its description in `infrastructure/.sqlx/`, written again when a query or a migration changes,** so that no build needs a database. Held by the offline build (`.cargo/config.toml`) and the check `queries`.

## Map

<!-- begin generated map -->
- [`application/`](application/): the use cases: they apply what the domain decides, and talk to ports.
- [`domain/`](domain/): the pure core: no clock, no network, no file and no randomness.
- [`infrastructure/`](infrastructure/): the adapters: they implement the ports, and speak to outside systems.
- [`ports/`](ports/): the traits that the layers above call and infrastructure implements.
<!-- end generated map -->

## Language

Owns: no word.

Reads from access's page: every word that access uses, first token, type (of a token) and database role among them, as [`docs/spec/access.md`](../../../docs/spec/access.md) states it; each keeps the page's sense.

Never says: session, for a person signed in; role alone, for a database role; front or engine, for either database role; lane; ledger; check, resource or step without its qualifier.

## Commands

```sh
cargo test --package firstorder-access-domain  # the crate's tests
cargo xtask verify --member crates  # the store's too, on a Postgres that it starts
# The store's and the application's tests alone (the server: `../../utils/pg/AGENTS.md`):
FIRSTORDER_TEST_POSTGRES_URL=<its address> cargo nextest run --package firstorder-access-infrastructure --package firstorder-access-application
# The descriptions, as `cargo xtask explain queries` says:
cargo clean --package firstorder-access-infrastructure
SQLX_OFFLINE=false SQLX_OFFLINE_DIR=crates/contexts/access/infrastructure/.sqlx DATABASE_URL=<its address> cargo check --package firstorder-access-infrastructure --all-targets
```
