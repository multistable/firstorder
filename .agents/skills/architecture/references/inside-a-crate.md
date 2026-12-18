# Inside a crate

How a crate is laid out, so that a path says what a file is for. Open this before you add a module, a folder or a file to a crate, and before you part a file.

## The root

**From its second file on, a crate's root is its `//!` text, its `mod` lines and what it publishes, and nothing else,** so that the root is where a reader finds the way, and never where the work is done. A crate of one file is that file, as [`crates/cli/cli/src/lib.rs`](../../../../crates/cli/cli/src/lib.rs) is. A program's `main.rs` holds its `main` as well, and what `main` alone calls.

Exemplar: [`crates/wire/src/lib.rs`](../../../../crates/wire/src/lib.rs) is its text, eight `mod` lines and seven `pub use`.

The same holds for a module that has parts: the file that names them holds its text and their `mod` lines. [`tools/xtask/src/checks.rs`](../../../../tools/xtask/src/checks.rs) is one sentence and the `mod` lines of [`tools/xtask/src/checks/`](../../../../tools/xtask/src/checks/map.rs).

Held by review.

**Nothing is `pub` that its crate does not publish.** What a module gives the rest of its crate is `pub(crate)`.

Held by `unreachable_pub`.

## A file is one thing

**A file is named for the one thing that it holds,** and its first line of `//!` says what that is.

Exemplar: [`crates/wire/src/`](../../../../crates/wire/src/lib.rs) holds `envelope.rs`, `refusal.rs`, `next.rs`, `description.rs`, `context.rs`, `row.rs`, `open.rs` and `generated.rs`, each for the one shape or the one act of its name.

**No file and no folder gathers a kind of code across concepts:** no `utils`, `helpers`, `common`, `misc`, `models` or `handlers` inside a crate. A helper lives in the file of the concept that it serves, and one that two files share lives in the lower of the two. The row `utils` is another thing: each of its crates does one thing, for two crates that use it.

Held by review.

## One direction

**The modules of a crate import one another in one direction,** so that no two need each other, and each is read without the ones above it. A module that would need one above it holds a concept that belongs lower: move the concept, never add the `use`.

Exemplar: in `firstorder-wire`, `envelope.rs` reads `refusal.rs` and `next.rs`, and neither reads it.

Held by review.

## How large

A file of code holds at most 500 lines, and a folder at most 15 files of code. A file near its size is parted by concept, into files that are each named for what they hold, and never into numbered parts. [`coding-style`](../../coding-style/SKILL.md) gives every size, a function's among them.

Held by STRUCT-001 and STRUCT-006.

## Where the tests sit

The tests that use a crate from outside stand in one folder, `tests/<crate>/`, whose `main.rs` names the other files: [`crates/wire/tests/wire/main.rs`](../../../../crates/wire/tests/wire/main.rs).
