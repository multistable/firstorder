Whether a change may merge, and merging it.

The context `landing`, which holds four crates today, each in the package `firstorder-landing-<folder>`: `domain/`, its rules; `ports/`, the forge as a port, and the forge tokens of the program's app as another; `infrastructure/`, the forge read on GitHub, its deliveries told from anyone else's and read into what they say, and the forge tokens minted and revoked there; and `application/`, its use cases. What landing does, in its words and its laws, is its page's: [`docs/spec/landing.md`](../../../docs/spec/landing.md). This hub says where the code of it stands. The shapes that it reads and answers are the published language's, in [`crates/wire`](../../wire/AGENTS.md).

## Rules

- **A law enters the page with the test that holds it, and the code keeps no rule that the page does not state,** so that the page is landing as it runs. Held by review.
- **What the program does not know of the forge waits, and never passes:** a state of a status that it does not know is one that runs, a pull that the read did not reach waits for nobody, and a pull as read refuses a key that it does not know. Held by the tests of laws 1 and 4, and by `each_shape_of_a_pull_as_read_refuses_a_key_that_it_does_not_know`. The one thing that it cannot hold is a status of an apply that has not reported at all: an apply is read from the statuses that have, as law 6 says, and `an_apply_is_read_from_the_statuses_that_have_reported` holds it.
- **Each port is earned, and named here with the reason that earned it,** so that no port stands for nothing: `Forge`, and `ForgeTokens`, since the forge stands outside the program and a test needs a stand-in for it. What signs a proof (of the app), `AppKey`, is no port: no use case asks it anything, and it stands beside the adapter that takes it from whoever puts the program together. Held by review.
- **A recorded answer of GitHub keeps only the headers that the adapter reads, and is read whole before it is committed,** so that nothing of the account that asked is published. Held by `infrastructure/examples/record.rs` and by review.
- **A context above reaches landing through `application/`'s `Landing`, `Asking`, `Failed` and `Heard`, its `AppTokens` with the values that this takes and answers, the published language and, in tests, `testing` alone,** so that it holds no port of landing's. Held by review.
- **A token and a proof are secrets, which no form of the code writes:** a `ForgeToken` has no `Display`, its `Debug` writes when it ends alone, `ForgeToken::reveal` is the one way to its text, and a proof (of the app) never leaves the adapter that made it. A test compares the text of either with `assert!`, and never with `assert_eq!`, which would print it. Held by `nothing_writes_a_token_or_a_proof` and by review.
- **A limit is a named constant that the page states,** such as `BEHIND_MOST`, so that a reader finds it in one place. Held by review.

## Map

<!-- begin generated map -->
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
cargo test --package firstorder-landing-infrastructure  # the adapter's
```
