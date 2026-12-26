Who is asking, and what they may do.

The context `access`, in four crates, `firstorder-access-<folder>`: `domain/`, its rules: a token, its type and its hash, an address, the owners, the default roles and the relations, the check of a permission and of a grant's giving and revoking, pure, which only it permits, a request to sign in, with the judgement of its return and of an identity token's claims, and a member's invitation and binding; `ports/`, its store's port and suite, and what an organisation is made from; `infrastructure/`, its store on Postgres; and `application/`, its use cases: an organisation's making, the first token, a grant's giving and its revoking, and a token's bearer. This hub speaks for each. Its port, `Store`, is its store's, which the map earns: [`ports-as-one-value.md`](../../../.agents/patterns/ports-as-one-value.md). Its store is one organisation's: it writes in a unit of the board's store bound to that organisation, and makes the organisation in a unit that its caller begins bound to none. Its words and laws are its page's: [`docs/spec/access.md`](../../../docs/spec/access.md).

Which judge decides who may act on a card today, the check of a permission or board's tables, is the page's to say, and is said there once: [`docs/spec/access.md`](../../../docs/spec/access.md).

## Rules

- **A law enters the page with the test that holds it, and the code keeps no rule that the page does not state,** so that the page is access as it runs. Held by review.
- **A token is kept by its hash alone, and no `Debug`, line or row holds its text:** only the file that `serve --first-token` writes does, and no value that the program's step returns holds it. Held by law 1's tests, by `a_tokens_debug_writes_its_type_alone` and `wire`'s `the_debug_of_credentials_writes_the_address_alone`, and by `Token`, which has no `Display`.
- **Whether a token has ended is the database's to say, by its clock:** the process reads none, and a caller compares no time. The times of a request to sign in, of an identity token and of an invitation are compared by `domain/`, with the unit's time that the store read, which its caller hands in, and never with the process's clock. Held by the tests of laws 2, 21, 22 and 25, and by `clippy.toml`.
- **Each migration grants the database roles as law 16 says, to the names that its run is told, under the keys that the crate's manifest declares under `[package.metadata.migrations]`, and makes no role,** so that the store can run as either and pass no row rule by, which `serve` does not do yet, as the page's database role says. Held by law 16's tests, by `the_database_roles_pass_no_row_rule_by`, by the suite, which holds the store to each clause as the database role that will run it in production, and by the check `queries`, which tells each migration what the manifest declares.
- **The tokens' column `kind` keeps its first name and holds a token's type,** since [every migration leaves the schema readable by the release before it](../../../docs/decisions/2026-12-21-a-history-of-migrations-may-hold-later-ones.md), and a rename would leave the release before with no column to read. Held by `a_tokens_row_takes_a_types_word_alone`, and by the check `queries`.
- **Every statement of the store that reads or writes an actor, a token or a grant names the store's organisation, beside the row rule of its table,** so that the migrations' database role, which owns the tables and which `serve` runs as today, still reaches no other organisation's rows. Held by the six clauses run as it, `an_organisations_actors_and_tokens_are_not_found_under_another_as_the_migrations_database_role`, `each_organisation_keeps_a_platform_of_its_own_as_the_migrations_database_role`, `a_token_is_refused_for_the_platform_of_its_own_organisation_as_the_migrations_database_role` and `a_unit_of_another_organisation_or_of_none_is_misused_as_the_migrations_database_role`, in the store's [`suite.rs`](infrastructure/tests/infrastructure/suite.rs), and `an_organisations_grants_are_not_found_under_another_as_the_migrations_database_role` and `a_grant_that_another_organisation_keeps_is_not_revoked_as_the_migrations_database_role`, in its [`grants.rs`](infrastructure/tests/infrastructure/grants.rs).
- **The check of a permission has one caller outside `domain/`, the function `check` of `application/`, which writes the log line of a refusal,** so that one refused check is one line, whichever use case asked. Held by law 29's test, for the use cases that there are, and by review, for a new caller of the domain's.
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

Never says: what access's page never says, as its `Never says` lists it.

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
