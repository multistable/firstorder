# The file to copy

Where the tree does one thing in more than one way, each line here names the file to copy. The rule that a copy keeps is stated where its line links, and nowhere here.

## Without it

A change copies the first way that it finds, and the ways grow with each change after it.

## In the tree

- **A number on the wire:** `PullNumber`, the type that landing gives a pull's number, in [`crates/wire/src/landing/names.rs`](../../crates/wire/src/landing/names.rs), as [`types.md`](../skills/coding-style/references/types.md#an-id-is-a-type-and-so-is-a-unit) asks of an id.
- **The greatest number that JSON keeps exactly:** the constant `GREATEST_EXACT`, which the board's line holds, in [`crates/wire/src/board/line.rs`](../../crates/wire/src/board/line.rs).
- **A flag that is absent where it is false:** a `bool` read with `#[serde(default)]`, as `hidden` is in a board of the policy, in [`crates/wire/src/policy/boards.rs`](../../crates/wire/src/policy/boards.rs). Where the shape is also written, [`types.md`](../skills/coding-style/references/types.md#a-set-that-may-grow-says-so) says how a field stays out of `required`.
- **A module of `wire` with parts:** while `crates/wire/src/` holds as many files of code as STRUCT-006 allows, a block in [`crates/wire/src/lib.rs`](../../crates/wire/src/lib.rs) that holds its `mod` lines and its `pub use`, and whose comment says where its files stand, as `log`'s does; where the folder has room, a file of its own with its `//!`, its `mod` lines and its `pub use`, as [`crates/wire/src/flow.rs`](../../crates/wire/src/flow.rs) is.
- **A pattern in a published schema:** `#[schemars(pattern(…))]`, as `OrganisationId` takes it, in [`crates/wire/src/access.rs`](../../crates/wire/src/access.rs).
- **A store's reading of a Postgres failure:** `Reading::from`, then the store's own `stored`, as the flow's store reads one, in [`crates/contexts/flow/infrastructure/src/failures.rs`](../../crates/contexts/flow/infrastructure/src/failures.rs).
- **A domain type for what `wire` already says:** `wire`'s type, taken as it is, as the board's `Card` takes `Holder`, `Role` and each tag's `TagAdded`, in [`crates/contexts/board/domain/src/card.rs`](../../crates/contexts/board/domain/src/card.rs), since [a copy of a type](../skills/architecture/references/across-contexts.md#what-never-crosses) is never written twice. A type of the domain's own holds what `wire`'s does not, as its `Check` holds a check's setter beside `wire`'s `CheckSet`.
- **A store's tests' empty database, and the database role that a test runs the store as:** `StoreDatabase`, in [`crates/utils/pg/src/store_database.rs`](../../crates/utils/pg/src/store_database.rs), whose default is the callers' database role, which a row rule binds: a test that runs the store as another names it, and one that runs a clause again as another ends its name with it, as `_as_the_migrations_database_role`.
- **What a store's tests take beside it:** `Empty`, the board's, in [`crates/contexts/board/infrastructure/src/testing.rs`](../../crates/contexts/board/infrastructure/src/testing.rs): made by `StoreDatabase`, each of its calls answering its failure and `unshaped` taking its timeouts, its port's `Stores` answering `both` and `waiting` by `TestDatabase::both` and `TestDatabase::waiting`, and the versions that its history holds read by `TestDatabase::versions`.
- **A store with one call twisted:** `Twisted`, in [`crates/contexts/board/ports/src/suite/stores/twisted.rs`](../../crates/contexts/board/ports/src/suite/stores/twisted.rs).
- **A use case over two contexts' stores in one unit:** `first_token`, in the board's [`application/src/first_token.rs`](../../crates/contexts/board/application/src/first_token.rs).
- **An endpoint by organisation:** the board's, in [`crates/contexts/board/api/src/lib.rs`](../../crates/contexts/board/api/src/lib.rs): its row stands in the table of `wire::endpoints`, which it is mounted from, its path begins `/v1/orgs/{org}`, it holds the token to that organisation by `token_at` before any store is made, and it calls what makes an organisation's stores once, for its own request.
- **A collection's spec:** `SettingsSpec`, in [`crates/wire/src/object/settings.rs`](../../crates/wire/src/object/settings.rs): it is flat, each field may be absent and says in its schema where the value in force then comes from, `in_force` gives the values and the defaults, and its samples hold an empty one. A field that is fixed when the object is made is marked as `prefix` is, in [`crates/wire/src/object/board.rs`](../../crates/wire/src/object/board.rs).
- **An object read over HTTP:** the settings': their row in [`crates/wire/src/endpoints/settings.rs`](../../crates/wire/src/endpoints/settings.rs), their contract as an envelope of the object in `generated.rs`, and their handler in [`crates/contexts/board/api/src/objects.rs`](../../crates/contexts/board/api/src/objects.rs).
- **An object's read, as a use case:** `settings`, in [`crates/contexts/board/application/src/objects.rs`](../../crates/contexts/board/application/src/objects.rs): the policy kept last and what is kept of the object, read once by `policy_and_object`, the spec taken from the one, the generation and the manager from the other, its etag worked out, and `Object::new`.
- **What a unit that writes the policy does first:** `keep_policy_files`, in [`crates/contexts/board/application/src/policy.rs`](../../crates/contexts/board/application/src/policy.rs): `lock_policy`, and only then the read of the last policy that it judges by.
- **A helper that the host's unit tests and its built program's tests share:** one file of `tests/shared/`, which each side reaches by `#[path]`: the unit tests from [`src/main.rs`](../../crates/hosts/firstorder/src/main.rs), or from the one module of tests that uses it, and the built program's from [`tests/firstorder/main.rs`](../../crates/hosts/firstorder/tests/firstorder/main.rs), as [`unreached.rs`](../../crates/hosts/firstorder/tests/shared/unreached.rs) is.
- **A raw HTTP request in a test of the built program:** `request`, in [`crates/hosts/firstorder/tests/firstorder/calls.rs`](../../crates/hosts/firstorder/tests/firstorder/calls.rs).

## What holds it

Held by review, as code written twice: the fourth question of [`REVIEW.md`](../../REVIEW.md).
