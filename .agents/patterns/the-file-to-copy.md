# The file to copy

Where the tree does one thing in more than one way, each line here names the file to copy. The rule that a copy keeps is stated where its line links, and nowhere here.

## Without it

A change copies the first way that it finds, and the ways grow with each change after it.

## In the tree

- **A number on the wire:** `PullNumber`, the type that landing gives a pull's number, in [`crates/wire/src/landing/names.rs`](../../crates/wire/src/landing/names.rs), as [`types.md`](../skills/coding-style/references/types.md#an-id-is-a-type-and-so-is-a-unit) asks of an id.
- **The greatest number that JSON keeps exactly:** the constant `GREATEST_EXACT`, which the board's line holds, in [`crates/wire/src/board/line.rs`](../../crates/wire/src/board/line.rs).
- **A flag that is absent where it is false:** a `bool` read with `#[serde(default)]`, as a board's `hidden` is in [`crates/wire/src/policy/boards.rs`](../../crates/wire/src/policy/boards.rs). Where the shape is also written, [`types.md`](../skills/coding-style/references/types.md#a-set-that-may-grow-says-so) says how a field stays out of `required`.

## What holds it

Held by review, as code written twice: the fourth question of [`REVIEW.md`](../../REVIEW.md).
