Whether a change may merge, and merging it.

The context `landing`, which holds four crates today, each in the package `firstorder-landing-<folder>`: `domain/`, its rules; `ports/`, the forge as a port; `infrastructure/`, the forge read on GitHub; and `application/`, its use cases as a context above reaches them, one value, `Landing`, that the host builds with its forge, and what a reading of a card's pulls found, `Read`. What landing does, in its words and its laws, is its page's: [`docs/spec/landing.md`](../../../docs/spec/landing.md). This hub says where the code of it stands. The shapes that it reads and answers, a pull as read or as found, a card's key, the policy's `repositories.toml` and its tags' requirements, the board's checks and the time, are the published language's, in [`crates/wire`](../../wire/AGENTS.md).

## Rules

- **A law enters the page with the test that holds it, and the code keeps no rule that the page does not state,** so that the page is landing as it runs. Held by review.
- **What the program does not know of the forge waits, and never passes:** a state of a status that it does not know is one that runs, a pull that the read did not reach waits for nobody, and a pull as read refuses a key that it does not know. Held by the tests of laws 1 and 4, and by `each_shape_of_a_pull_as_read_refuses_a_key_that_it_does_not_know`. Why a pull was not found is a failure (of the forge), which `Forge` gives for each pull apart. The one thing that it cannot hold is a status of an apply that has not reported at all: an apply is read from the statuses that have, as law 6 says, and `an_apply_is_read_from_the_statuses_that_have_reported` holds it.
- **Each port is earned, and named here with the reason that earned it,** so that no port stands for nothing: `Forge`, since the forge stands outside the program and a test needs a stand-in for it. Held by review.
- **A recorded answer of GitHub keeps only the headers that the adapter reads, and is read whole before it is committed,** so that nothing of the account that asked is published. Held by `infrastructure/examples/record.rs` and by review.
- **A context above reaches landing through `application/` alone, in the published language and the application's own two values, and nothing of `domain/` or `ports/` is handed on,** so that it holds no port of landing's and reads no rule of it apart. Held by review.
- **A limit is a named constant that the page states,** such as `BEHIND_MOST`, so that a reader finds it in one place. Held by review.

## Map

<!-- begin generated map -->
- [`application/`](application/): the use cases: they apply what the domain decides, and talk to ports.
- [`domain/`](domain/): the pure core: no clock, no network, no file and no randomness.
- [`infrastructure/`](infrastructure/): the adapters: they implement the ports, and speak to outside systems.
- [`ports/`](ports/): the traits that the layers above call and infrastructure implements.
<!-- end generated map -->

## Commands

```sh
cargo test --package firstorder-landing-domain  # the rules' tests
cargo test --package firstorder-landing-application  # the use cases', over a stand-in forge
cargo test --package firstorder-landing-infrastructure  # the adapter's
```
