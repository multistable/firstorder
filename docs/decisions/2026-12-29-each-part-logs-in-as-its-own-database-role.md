# Each part of the server logs in as its own database role, and is refused where a row rule does not bind it

Status: accepted

## Context

- The record of two planes gives each of the control plane's two parts its own database role, and has `serve` run both in one process where no part is named: [`2026-12-23-two-planes-and-work-pulled-by-a-pool.md`](2026-12-23-two-planes-and-work-pulled-by-a-pool.md). This record narrows that last sentence.
- The record of organisations keeps their rows apart twice: each statement names its organisation, and a row rule binds the server's roles, which own no table and are no superusers: [`2026-12-23-organisations-are-native-in-shared-tables.md`](2026-12-23-organisations-are-native-in-shared-tables.md). The second line holds only where the role that a part runs as is one that the rule binds, and nothing in it says who sees to that.
- The record of 20 December has the program set the wait for a lock, and the time that a transaction may sit idle, on every connection that it opens: [`2026-12-20-postgres-is-reached-through-sqlx-and-one-crate-of-utils.md`](2026-12-20-postgres-is-reached-through-sqlx-and-one-crate-of-utils.md). This record narrows that too: what the program sends over them hides what a role's own settings say.
- A connection may log in as one role and run as another. Three facts of it, outside this repository, in PostgreSQL 17.11:
  1. One statement, `SET ROLE NONE`, sets it back to its login, whatever ran before (`doc/src/sgml/ref/set_role.sgml`). Where the login owns the tables, no row rule binds what follows (`doc/src/sgml/ddl.sgml`).
  2. The settings of a role are taken as it logs in, and `SET ROLE` takes none of them (`doc/src/sgml/ref/set_role.sgml`). So the bounds that one gives the role that a part runs as are never in force, and the login's are.
  3. A login that can be switched to both parts' roles, and that makes the tables, is the owner of the tables or a superuser.

## Decision

- **One login, one role, one part.** The front's connections log in as the callers' database role and run as it, and the engine's as the platform's. A login that is switched to another role is refused.
- **One check as a part starts, the same everywhere, with no way round it.** Before a part says a line, answers a request or begins to follow the log, a connection of its database is read as it opened. The part is refused where the connection runs as another role than it logged in as; where that role owns a table, is a member of one that does, is a superuser or may bypass a row rule; where an organisation's key is set on it already; and where either of the two waits has no bound. The refusal says which of these it is, for which part, and what a person does. No flag and no form of the program leaves the check out.
- **The two bounds are each role's own settings,** or the database's or the server's. The program sends none of its own over them, so that what the check reads is what an operator set.
- **A process that runs both parts holds a database for each.** `up` takes the address that it was given or made and changes its user to each part's role, and nothing else. It is one path, on a Postgres of `up`'s own and on a database that a person names.
- **`up` makes the two roles so that they may log in,** each with its two bounds and with no password: the program writes no password into a statement. It lets one that is there and may not log in do so, where it may alter it.
- **`serve` runs one part, and its line names it.** With none named it is refused, and the refusal names the two parts, and `up`, which runs both on one machine: one address is one login, and so one part.

## Alternatives

- **One login that is switched to each part's role,** by an option of the address or a setting. Refused for the three facts: one statement passes the row rule by; the role's own bounds are never in force; and the check, to let it start, would have to let an owner or a superuser through, so that it could not tell this form from a mistake.
- **A process that runs both parts as the tables' owner, on one machine,** and as two roles in a cell. Refused: the two would differ in what binds them, and a fault of a grant or of a row rule would first show in a cell.
- **A flag that leaves the check out.** Refused: it would be set once, for a reason of one day, and stay.
- **A second address, or a flag of `serve` for the second login.** Refused: `serve` would take two logins and hold what each part of a cell must not hold of the other's. Where one process runs both, `up` derives the second.
- **A password that `up` draws and gives each role.** Refused: it would stand in a statement, which a server may log, and would have to be kept somewhere for the next start.
- **The program's own two waits, sent on each connection, beside the role's.** Refused: the check would read what the program had just sent, and never find that an operator set none.

## Consequences

- `up --database` asks more of the database that it is given: the server must let the two roles log in as it lets the address's own user in, with the same password, or with none where it asks none. Where it does not, `up` is refused before it serves, with the two statements that a person runs there.
- A line that ran `serve` with no part no longer runs. On one machine, `up` takes its place; in a cell, each workload names its part.
- Whoever deploys gives each role its two bounds. A role that is given none does not start its part. A command that is no part, as the job that brings the tables, is not checked, and waits as its own role's settings say.
- A process that runs both parts opens connections for each.
- The check is made as a part starts. A role that is changed while its part runs is found at the next start.
- Its home is access's page, [`docs/spec/access.md`](../spec/access.md), law 16, which names what holds it.
