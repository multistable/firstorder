What happens next to a piece of work.

The context `flow`, which holds one crate today: `domain/`, its rules, in the package `firstorder-flow-domain`. What flow does, in its words and its laws, is its page's: [`docs/spec/flow.md`](../../../docs/spec/flow.md). This hub says where the code of it stands.

## Rules

- **A law enters the page with the test that holds it, and the code keeps no rule that the page does not state,** so that the page is flow as it runs. Held by review.
- **The run is folded from the log alone, and a turn's line (of the log) is matched by the turn's state first; the board's kinds, which say nothing of a turn, are named in one arm,** so that a kind added to the log stops the build until the run says what that kind does to it. Held by SUM-001.

## Map

<!-- begin generated map -->
- [`domain/`](domain/): the pure core: no clock, no network, no file and no randomness.
<!-- end generated map -->

## Commands

```sh
cargo test --package firstorder-flow-domain  # the crate's tests
```
