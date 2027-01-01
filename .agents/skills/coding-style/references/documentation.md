# Documentation

What a file, an item and a comment say, and in which form. Open this before you write a `//!` or a `///`, add a public item, write a comment, or take text from another project.

## A file says what it is

**Every file opens with its licence line, and then says what it is,** so that a reader knows what a file is for before reading its code.

In Rust:

- The first line is `// SPDX-License-Identifier: Apache-2.0`. A form that carries no comment has a line of [`REUSE.toml`](../../../../REUSE.toml) in its place.
- The second line opens the `//!` text. Its first sentence says what the file holds. What follows says why it exists, and what a caller may rely on, where that is not plain.
- A crate's root says what the crate is, and its manifest's `description` says the same in one sentence.

Exemplar: [`crates/wire/src/envelope.rs`](../../../../crates/wire/src/envelope.rs), whose text says what the envelope is and why an answer is two types.

Held by `missing_crate_level_docs`, for a crate's root. For every other file, by review.

## Every item is documented

**Every public item has a doc comment, and so has a private one,** since the next reader of a private function is as new to it as any caller.

- The first line is one sentence, in the third person and the present tense: "Returns the answer to `words`.", never "Return the answer" and never "This function returns".
- It says what the item is or gives, in the words of its part. It does not say the signature again.
- A function that can fail says when, under `# Errors`. One that can panic says when, under `# Panics`.
- A field and a case of an enum each have their line.
- A name of the code stands in backticks, and a link to an item is written as rustdoc's own: [`crates/wire/src/lib.rs`](../../../../crates/wire/src/lib.rs) links `generated` so.

Exemplar: `run`, in [`crates/cli/cli/src/answers.rs`](../../../../crates/cli/cli/src/answers.rs).

Held by `missing_docs`, for what a crate publishes, and by `missing_errors_doc` and `missing_panics_doc`, for a public function. The rest is held by review.

## A link resolves, and an example runs

- A link in a doc comment leads to an item that exists, and that its reader can see. A web address is written between `<` and `>`.
- An example under `# Examples` is a test: it is built and run, so it asserts what it shows.

Held by `broken_intra_doc_links`, `private_intra_doc_links`, `bare_urls` and `redundant_explicit_links`, in the check `rustdoc`, and by the check `examples`. The check `rustdoc` reads the items that `cargo doc` writes a page for: a link on a private item of a library is held by review.

## A comment says why

**A comment says why the code is as it is, and never what it does,** which the code says. Write one where a reader would otherwise ask: a choice between two ways, a case that looks forgotten and is not, an order that matters.

- A comment holds for its code. Change it in the change that makes it false.
- A comment says nothing of how the code came to be: no history, no name of a person, no "new" and no "old". The commits hold that.
- A setting says why beside it, as each lint of the root [`Cargo.toml`](../../../../Cargo.toml) does.

Held by review. STRUCT-010 asks a model, as advice, whether what is said above a function and within it is true of its code.

## Text that follows another project's

**A file that follows another project's text says so:** in its opening text, with the project, the commit and whose it is, and in [`REUSE.toml`](../../../../REUSE.toml), in the block of that project and commit.

Exemplar: the opening text of [`tools/xtask/src/finding.rs`](../../../../tools/xtask/src/finding.rs), and [`tools/xtask/ORIGIN.md`](../../../../tools/xtask/ORIGIN.md), which says what the tool took and what differs.

Held by review.
