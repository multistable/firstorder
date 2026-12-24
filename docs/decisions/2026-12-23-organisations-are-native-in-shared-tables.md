# Organisations are native to the program, in shared tables, with row-level security as the second line

Status: accepted

## Context

- **The program serves one team today.** No table holds an organisation, and every migration of the three contexts' stores is written for one install: [`crates/contexts/board/infrastructure/migrations/`](../../crates/contexts/board/infrastructure/migrations/0001_the_log.sql), with access's and flow's beside it.
- **A connection reaches every row.** [`Database`](../../crates/utils/pg/src/database.rs) hands out transactions on connections that a store uses as it likes. A test connects as the migrations' role, which owns every table, or as a role that it names ([`crates/utils/pg/src/test_database.rs`](../../crates/utils/pg/src/test_database.rs)), and only the role that it names is bound by a rule of the database.
- **One lock for all tokens.** Access takes the tokens' lock under one constant name ([`crates/contexts/access/infrastructure/src/store.rs`](../../crates/contexts/access/infrastructure/src/store.rs)), so every caller that makes a token waits on every other.
- **The engine follows one log.** Flow's engine holds one lease and one place in the log, and reads one policy: [`docs/spec/flow.md`](../spec/flow.md).
- [`2026-12-20-postgres-is-reached-through-sqlx-and-one-crate-of-utils.md`](2026-12-20-postgres-is-reached-through-sqlx-and-one-crate-of-utils.md) left listening (`LISTEN`) and a role for each context out until their first user. This record narrows it: it refuses both, and gives the database's roles to the server's two parts.
- A key added to every table costs the least before any deployment holds data that a migration must carry.

## Decision

A deployment of the program serves many organisations. Each organisation's data is in tables that all organisations share.

- **The key.** An organisation's id is a slug, given when it is made, never changed, and never given to another once its organisation is removed. Every table that holds an organisation's data carries it, first in its primary key and in every unique key, unique index and foreign key. So no row can point into another organisation, and no unique key tells one organisation of another's values.
- **First line: a store is built for one organisation.** The database that the stores of keyed tables are built from is bound to one organisation when it is made. It gives transactions alone, and each transaction sets the key in its first statement. No store's call takes an organisation, so no call can be given the wrong one. A database that is bound to no organisation is reached only from the call sites that a rule of the door lists: the migrations, the engine's lease and its reads of what moved and what is due, routing a delivery to its organisation, readiness, and the operator's commands.
- **Second line: row-level security on every table with the key.** The server's roles own no table and are not superusers, so the rule binds them. A missing or empty key gives no rows. The rule catches a query that forgot the key. It is no wall against a server that was taken over, which can set the key itself.
- **The tests run as the server's roles,** never as the superuser, so that a test of the second line can fail.
- **Roles belong to the server's two parts, not to contexts:** the part that answers requests, and the engine.
- **The engine looks, and is not told.** Once a second, it reads which organisations' logs are past its place, in one statement over tables that hold ids, numbers and times alone. No notice is sent. Each beat is shared out among the organisations that have work. A card that another unit has locked is passed over at once, and never waited on.
- **The tokens' lock is each organisation's own.**
- **An address tells nothing.** An organisation that does not exist, one that was removed, and one that is not the caller's all get the same refusal.

## Alternatives

- **A schema for each organisation.** Refused: the catalogue grows with every organisation, each migration runs once per schema, and the engine's one look becomes a query per schema.
- **A database for each organisation.** Refused: each needs connections of its own, so the number of organisations is bounded by the server's connections, and the engine would hold one for each.
- **One install for each team.** Refused: one deployment could then serve one team alone, and every team would have to run the program to use it.
- **Row-level security alone.** Refused: a query that forgets the key would be caught only when it runs. A store built for one organisation makes the key impossible to forget.
- **The key passed to every call of a store.** Refused: one wrong argument would read another organisation's rows, and only the second line would catch it.
- **A notice (`LISTEN`) when an organisation's log moves.** Refused: it would put every organisation's commits through one queue, and a pooling proxy in front of the database does not carry it.
- **A role for each context.** Refused: the contexts share one unit of the store, so a unit would need every context's role. What the database must tell apart is the part that the internet reaches from the part that holds the keys.

## Consequences

- Every key is wider by one column. An organisation's writes wait on its own row of the log's head, one commit after another, which bounds how fast one organisation can write.
- A card's id is chosen by its creator, so two organisations can hold cards with the same id. The engine reads across organisations only while it is bound to none.
- A test of every store runs in a fresh organisation. A catalogue test holds every keyed table to its rule, and names each table that stands outside it with its reason.
- Built: a database bound to one key, whose transactions each set it first, and a test database that a role of the test's naming reaches, in [`crates/utils/pg`](../../crates/utils/AGENTS.md). Not built yet: the rest. The change that brings organisations writes their rules into the page of access ([`docs/spec/access.md`](../spec/access.md)), the log's order into the board's page, and the beat's shares into flow's page, and each points here.
