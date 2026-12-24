# The file to copy

Where the tree does one thing in more than one way, each line here names the file to copy. The rule that a copy keeps is stated where its line links, and nowhere here.

## Without it

A change copies the first way that it finds, and the ways grow with each change after it.

## In the tree

- **A number on the wire:** `PullNumber`, the type that landing gives a pull's number, in [`crates/wire/src/landing/names.rs`](../../crates/wire/src/landing/names.rs), as [`types.md`](../skills/coding-style/references/types.md#an-id-is-a-type-and-so-is-a-unit) asks of an id.
- **The greatest number that JSON keeps exactly:** the constant `GREATEST_EXACT`, which the board's line holds, in [`crates/wire/src/board/line.rs`](../../crates/wire/src/board/line.rs).
- **A flag that is absent where it is false:** a `bool` read with `#[serde(default)]`, as `hidden` is in a board of the policy, in [`crates/wire/src/policy/boards.rs`](../../crates/wire/src/policy/boards.rs). Where the shape is also written, [`types.md`](../skills/coding-style/references/types.md#a-set-that-may-grow-says-so) says how a field stays out of `required`.
- **A module of `wire` with parts:** a file of its own with its `//!`, its `mod` lines and its `pub use`, as [`crates/wire/src/flow.rs`](../../crates/wire/src/flow.rs) is, and never a block written inside `lib.rs`, as [`inside-a-crate.md`](../skills/architecture/references/inside-a-crate.md#the-root) says of a module that has parts.
- **A pattern in a published schema:** `#[schemars(pattern(…))]`, as `OrganisationId` takes it, in [`crates/wire/src/access.rs`](../../crates/wire/src/access.rs).
- **A store's reading of a Postgres failure:** `Reading::from`, then the store's own `stored`, as the flow's store reads one, in [`crates/contexts/flow/infrastructure/src/failures.rs`](../../crates/contexts/flow/infrastructure/src/failures.rs).
- **A domain type for what `wire` already says:** none of the domain's own. The domain takes `wire`'s type, as the board's `Card` takes `CheckState`, `Holder` and `Role`, in [`crates/contexts/board/domain/src/card.rs`](../../crates/contexts/board/domain/src/card.rs), since [a copy of a type](../skills/architecture/references/across-contexts.md#what-never-crosses) is never written twice.
- **A store with one call twisted:** `Twisted`, in [`crates/contexts/board/ports/src/suite/stores/twisted.rs`](../../crates/contexts/board/ports/src/suite/stores/twisted.rs).
- **A use case over two contexts' stores in one unit:** `first_token`, in the board's [`application/src/first_token.rs`](../../crates/contexts/board/application/src/first_token.rs).
- **A helper that the host's unit tests and its built program's tests share:** a file of [`crates/hosts/firstorder/tests/shared/`](../../crates/hosts/firstorder/tests/shared/handed.rs), which [`src/main.rs`](../../crates/hosts/firstorder/src/main.rs) reaches by `#[path]`.
- **A raw HTTP request in a host's test:** `request`, in [`crates/hosts/firstorder/tests/firstorder/calls.rs`](../../crates/hosts/firstorder/tests/firstorder/calls.rs).

## What holds it

Held by review, as code written twice: the fourth question of [`REVIEW.md`](../../REVIEW.md).
