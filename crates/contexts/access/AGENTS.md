Who is asking, and what they may do.

The context `access`, in five crates, `firstorder-access-<folder>`: `domain/`, its rules: a token, its type, its hash and its bearer, an address, the owners, the default roles and the relations, what each kind of session declares, what an automation may do, the check of a permission and of a grant's giving and revoking, pure, which only it permits, a request to sign in, with the judgement of its return and of an identity token's claims, a member's invitation and binding, a browser's sign-in, and the opening of `up`'s pages; `ports/`, its store's port and its issuer's, each with its suite, what an organisation is made from, and the port of the routes (of an installation); `infrastructure/`, its store and the routes on Postgres, and an issuer that speaks OpenID Connect, asked over HTTPS, with, under the feature `testing`, a stand-in for one; and `application/`, its use cases: an organisation's making, the first token, a grant's giving and its revoking, who holds `admin` at the organisation, a member's inviting, by an admin or by whoever runs the program, signing in and unbinding, an automation's making, by whoever runs the program, a request to sign in, whoever comes back from their issuer, admitted, the person who runs `up`, signed in by its opening, and a browser's sign-in, a token's bearer, who calls, told to the caller alone, whose an installation (of an app) is, and the check of a command's caller, for a context above. This hub speaks for each. Its port, `Store`, is its store's, which the map earns: [`ports-as-one-value.md`](../../../.agents/patterns/ports-as-one-value.md); `Grants` is the part of it that a check needs, which every store has, so that a context above names no more than that; and `SignIns` is what signing in needs beside it, `Automations` what an automation's making does, and `Callers` what telling a caller who they are does, so that no other use case names any of the three. `Routes`, a port beside it that the map earns in the same way, is the cell's and bound to no organisation. Its third port, `Issuer`, is whom a cell trusts to say who a person is: an outside system, which a test needs a stand-in for. The fifth crate, `api/`, holds the addresses at which a person's browser signs in and out: they are no endpoints of `wire`'s table, and each says to a person no more than law 55 lets it. It holds one endpoint of that table too, `GET /v1/caller`, whose names `Names`, in `application/`, gives: board implements it, since the policy is board's. `Browsers`, in `application/`, is what whoever comes back, or shows the code of an opening, is signed in by, each call a whole unit: board implements it, since the log is board's. Its store is one organisation's: it writes in a unit of the board's store bound to that organisation, and makes the organisation in a unit that its caller begins bound to none. Its words and laws are its page's: [`docs/spec/access.md`](../../../docs/spec/access.md).

The check of a permission and board's tables both judge who may act on a card, the check first; how the two share it, and the one command that asks no permission, are said once, on the page: [`docs/spec/access.md`](../../../docs/spec/access.md).

## Rules

- **A law enters the page with the test that holds it, and the code keeps no rule that the page does not state,** so that the page is access as it runs. Held by review.
- **A token is kept by its hash alone, and no `Debug`, line or row holds its text:** only the file that `org create --first-token`, `automation create` or `up` writes does, and, once, the answer that makes a pool, in a type whose `Debug` leaves it out; no value that the program's step returns holds it. Held by law 1's tests, by `org_create_writes_its_first_admins_token_to_a_file_alone` and `automation_create_writes_its_token_to_a_file_alone`, by `a_tokens_debug_writes_its_type_alone` and `wire`'s `the_debug_of_credentials_writes_the_address_alone` and `the_answer_holds_the_token_beside_the_pool_and_prints_none`, and by `Token`, which has no `Display`.
- **An invitation's code, the state and the secret of a request to sign in, and the secret of a browser's sign-in are each kept by their digest alone, and answered once, by the use case that makes them,** so that nobody signs in by what a store holds; `org invite` writes the invitation's code to its new file alone, and to no answer and no log line; the code of the opening of `up`'s pages is kept so too, in the memory of `up` alone, which says it once, in the line that a terminal reads; and `api/` gives a browser the two secrets in its cookies alone, by the one module that names a cookie, `crates/http`'s `browser.rs`. Held by `the_store_keeps_no_code_but_its_digest` and `the_store_keeps_no_state_and_no_secret_but_their_digests`, by the tests of laws 21, 24 and 40, for their `Debug`, by `org_invite_writes_the_first_admins_code_to_a_file_alone`, by the tests of laws 64 and 65, and by `a_person_signs_in_from_a_browser_and_out`.
- **What an identity token says is believed only once `judge` has said so:** `Issuer` answers `Claims`, whose signature is checked and nothing else, and `returning`, its one caller for them, hands them on to be judged and reads none before. Held by law 22's tests, by `Proven`, which only `judge` makes, and by review, for a new caller of the port.
- **One use case admits a person whom an issuer knows, `admitted`, and one signs in the person who runs `up`, `opened`; each writes their browser's sign-in in the unit that judged them; and only that unit's end, by `UnkeptSignIn::keep`, makes the `KeptSignIn` that somebody is told of:** the domain's `admit`, which keeps nothing, is published by no name of `application/`, so that nobody is bound, or told that they are signed in, whose sign-in is not kept. Held by the tests and examples of laws 51 and 65.
- **Whether a token or a browser's sign-in has ended is the database's to say, by its clock:** the process reads none, but for how long an issuer has taken and how long ago its keys were asked for again, and a caller compares no time. The times of a request to sign in, of an identity token, of an invitation and of an opening are compared by `domain/`, with the unit's time that the store read, which its caller hands in, and never with the process's clock. Held by the tests of laws 2, 21, 22, 25, 40 and 64, and by `clippy.toml`.
- **Each migration grants the database roles as law 16 says, to the names that its run is told, under the keys that the crate's manifest declares under `[package.metadata.migrations]`, and makes no role,** so that the store can run as either and pass no row rule by. Held by law 16's tests, by the suite, which holds the store to each clause as the database role that runs its calls, and by the check `queries`, which tells each migration what the manifest declares.
- **The tokens' column `kind` keeps its first name and holds a token's type,** since [every migration leaves the schema readable by the release before it](../../../docs/decisions/2026-12-21-a-history-of-migrations-may-hold-later-ones.md), and a rename would leave the release before with no column to read. Held by `a_tokens_row_takes_a_types_word_alone`, and by the check `queries`.
- **The check of a permission has one caller outside `domain/` in what the program runs, the function `check` of `application/`, which writes the log line of a refusal,** so that one refused check is one line, whichever use case asked. Held by law 29's tests, for the use cases that there are, and by review, for a new caller of the domain's.
- **Each query of the store names its organisation as law 19 says, and is built against its description in `infrastructure/.sqlx/`, written again when a query or a migration changes,** so that no build needs a database. Held by law 19's tests, the offline build (`.cargo/config.toml`) and the check `queries`.

## Map

<!-- begin generated map -->
- [`api/`](api/): what callers come in by. It adapts a transport, and never decides.
- [`application/`](application/): the use cases: they apply what the domain decides, and talk to ports.
- [`domain/`](domain/): the pure core: no clock, no network, no file and no randomness.
- [`infrastructure/`](infrastructure/): the adapters: they implement the ports, and speak to outside systems.
- [`ports/`](ports/): the traits that the layers above call and infrastructure implements.
<!-- end generated map -->

## Language

Owns: no word.

Reads from access's page: every word that access uses, first token, type (of a token) and database role among them, as [`docs/spec/access.md`](../../../docs/spec/access.md) states it or reads it from below; each keeps the page's sense.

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
