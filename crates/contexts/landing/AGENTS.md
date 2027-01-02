Whether a change may merge, and merging it.

The context `landing`, which holds five crates today, each in the package `firstorder-landing-<folder>`: `api/`, the endpoint that the forge sends its deliveries to, over `Receiving`, which reads a request and answers it by the crate [`http`](../../http/src/lib.rs), as every endpoint does, and whose own tests ask it with no network; `domain/`, its rules; `ports/`, the forge, its deliveries, the guards (of a repository), the forge tokens of the program's app and the exchange (of a code) as five ports; `infrastructure/`, the forge read on GitHub, its deliveries told from anyone else's and read into what they say, the guards (of a repository), asked there, its workflows among them, each read from its file, the forge tokens minted and revoked there, and whose an installation is and whether it covers a repository, asked there; and `application/`, its use cases: `Landing`, over the forge; `AppTokens` and `AppExchange`, each over the port of its name; `guards`, which tells several repositories' guards, and `Receiving`, which takes a delivery in over its port, access's routes and the board's inbox. Their tests stand beside them, over a stand-in for each port, but that what becomes of a delivery in the stores of two contexts on one database is held in the host's `tests/engine/engine/arrivals/received.rs`. What landing does, in its words and its laws, is its page's: [`docs/spec/landing.md`](../../../docs/spec/landing.md). This hub says where the code of it stands. The shapes that it reads and answers are the published language's, in [`crates/wire`](../../wire/AGENTS.md).

## Rules

- **A law enters the page with the test that holds it, and the code keeps no rule that the page does not state,** so that the page is landing as it runs. Held by review.
- **What the program does not know of the forge waits, and never passes:** a state of a status that it does not know is one that runs, a pull that the read did not reach waits for nobody, a person of whom it did not say that they may write is taken for one who may not, and a pull as read refuses a key that it does not know. Held by the tests of laws 1, 4 and 32, and by `each_shape_of_a_pull_as_read_refuses_a_key_that_it_does_not_know`. The one thing that it cannot hold is a status of an apply that has not reported at all: an apply is read from the statuses that have, as law 6 says, and `an_apply_is_read_from_the_statuses_that_have_reported` holds it.
- **Each port is earned, and named here with the reason that earned it,** so that no port stands for nothing: `Forge`, `ForgeTokens` and `Exchange`, since the forge stands outside the program and a test needs a stand-in for it; and `Deliveries`, since what takes a delivery of the forge in answers whoever calls, and so holds the secret that the forge signs with and no `Forge`, whose credential acts there; and `Guards`, for the same reason as `Forge`, and apart from it since whoever sets the program up asks it and the engine never does, so that no stand-in for the forge that the engine reads has to answer for guards. What signs a proof (of the app), `AppKey`, is no port: no use case asks it anything, and it stands beside the adapter that takes it from whoever puts the program together. Held by review.
- **A recorded answer of GitHub keeps only the headers that the adapter reads, and is read whole before it is committed,** so that nothing of the account that asked is published. Held by `infrastructure/examples/record.rs` and by review.
- **A context above reaches landing through `application/`'s `Landing`, `Asking`, `Failed`, `Heard`, `Told` and `Came` with what it holds, its `AppTokens` and its `AppExchange` with the values that these take and answer, the published language and, in tests, `testing` alone,** so that it holds no port of landing's. `Receiving` is `api/`'s and the host's alone, since no context above takes a delivery in, and `guards` the host's. Held by review.
- **A token, a proof, a code and the client secret are secrets, which no form of the code writes:** a `ForgeToken` has no `Display`, its `Debug` writes when it ends alone, `ForgeToken::reveal` is the one way to its text, as `ForgeCode::reveal` is to a code's, and a proof (of the app), a person's token and the client secret never leave the adapter that holds them. A test compares the text of any with `assert!`, and never with `assert_eq!`, which would print it. Held by `nothing_writes_a_token_or_a_proof`, by `nothing_writes_the_token_that_a_repository_is_asked_by`, by `nothing_writes_a_code_a_token_or_the_clients_secret` and by review.
- **The right to read an organisation's members is asked with in one place,** the adapter's question of a membership, in `infrastructure/src/app.rs`, so that what the app was let do for one answer is used for no other. Held by `the_exchange_asks_these_addresses_and_no_other`, for that adapter, and by review.
- **What answers whoever calls holds no credential at the forge:** `api/` and `Receiving` hold the secret that the forge signs with, and neither names `Landing` or `Forge`, so that a fault of either reads no pull and writes nothing there. Held by review.
- **A limit is a named constant that the page states,** such as `BEHIND_MOST` and `DELIVERIES_AT_ONCE`, so that a reader finds it in one place. Held by review.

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

Reads from landing's page: every word that landing uses, change, pull, status and forge among them, as [`docs/spec/landing.md`](../../../docs/spec/landing.md) states it; each keeps the page's sense.

Never says: what landing's page never says, as its `Never says` lists it.

## Commands

```sh
cargo test --package firstorder-landing-domain  # the rules' tests
cargo test --package firstorder-landing-application  # the use cases', on their stand-ins
cargo test --package firstorder-landing-infrastructure  # the adapter's
cargo test --package firstorder-landing-api  # the endpoint's
```
