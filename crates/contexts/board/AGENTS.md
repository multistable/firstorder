What the work is, and what people decided about it.

The context `board`, which holds one crate today: `domain/`, its rules, in the package `firstorder-board-domain`. This hub speaks for that crate too. What the board does, in its words and its laws, is its page's: [`docs/spec/board.md`](../../../docs/spec/board.md). This hub says where the code of it stands.

## Rules

- **A law enters the page with the test that holds it, and the code keeps no rule that the page does not state,** so that the page is the board as it runs. Held by review.
- **A table of moves is data, and judges roles alone,** never the names that an install gives its columns, so that two installs move cards alike. Held by the golden file `domain/tests/domain/agent-moves.txt`.
- **A fact that no event folds yet is a field of the card that replay leaves empty,** of a closed type, until the piece that declares its event, so that a rule may read it today and no event is invented for it. The page lists the fields. Held by review.

## Map

<!-- begin generated map -->
- [`domain/`](domain/): the pure core: no clock, no network, no file and no randomness.
<!-- end generated map -->

## Commands

```sh
cargo test --package firstorder-board-domain  # the crate's tests
```
