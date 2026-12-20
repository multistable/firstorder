What happens next to a piece of work.

The context `flow`, which holds one crate today: `domain/`, its rules, in the package `firstorder-flow-domain`. What flow does, in its words and its laws, is its page's: [`docs/spec/flow.md`](../../../docs/spec/flow.md). This hub says where the code of it stands.

## Rules

- **A law enters the page with the test that holds it, and the code keeps no rule that the page does not state,** so that the page is flow as it runs. Held by review.
- **The run is folded from the log alone; each match that reads a line (of the log), for what it says to the run and whether it is news, names every kind, and a turn's line (of the log) is matched by the turn's state first,** so that a kind added to the log stops the build until the run says what that kind does to it. Held by SUM-001.
- **The step reads its card through its run and its situation alone,** so that flow keeps no copy of a fact that board says. Held by the signature of `next_step`.

## Map

<!-- begin generated map -->
- [`domain/`](domain/): the pure core: no clock, no network, no file and no randomness.
<!-- end generated map -->

## Language

Owns:

- **situation**: what a step reads of its card besides its run, `Situation`, in the sense of flow's page.

Reads from below: board's words, as flow's page names them.

Never says: standing, for the situation; lane.

## Commands

```sh
cargo test --package firstorder-flow-domain  # the crate's tests
```
