# Lints and suppressions

Where the lints are set, how a finding is read and mended, the one form of a suppression, and the sizes. Open this when a lint or a rule reports a finding, before you silence one, and before you add one.

## The lints are set once

**The workspace's lints are set in one place, each is denied, and every crate takes them,** so that every lint reaches every crate, and `cargo clippy` alone refuses what CI refuses.

- They stand under `[workspace.lints]` of the root [`Cargo.toml`](../../../../Cargo.toml), each with a comment that says why. Their thresholds, and the calls that are refused, are in [`clippy.toml`](../../../../clippy.toml).
- A crate's manifest holds `[lints]` with `workspace = true`, and nothing else. A crate sets no lint of its own.
- Clippy's `all` and `pedantic` are denied whole. A single lint that is named there overrides its group.

Held by LINTS-001.

## Reading a finding

`cargo xtask verify` prints one line for each fault, whichever tool found it:

```text
[rule] path:line: what is wrong — fix: what to do
```

| The rule reads | It is | To know more |
|---|---|---|
| an id, such as `SUM-001` | a rule of ours | `cargo xtask explain SUM-001` |
| `clippy/<lint>`, `rustc/<lint>`, `rustdoc/<lint>` | a lint of that tool | `cargo xtask explain clippy/<lint>` prints the rule of ours that the lint holds, or else where its tool explains it |
| `cargo-deny/<code>` | the policy of [`deny.toml`](../../../../deny.toml) | [`the-map.md`](../../architecture/references/the-map.md), on a crate from outside |
| `betterleaks/<rule>` | a secret, under SECRET-001 | revoke it first: it may have been read. Where the line holds none, write it otherwise: nothing turns the scan off for one line |
| a check's name, such as `rustfmt` or `test` | what that check's tool found and named no rule for | the `fix` of the line |

A line that opens with `tool` and the tool's name is no finding: the tool could not judge. Do what its fix says, and run the check again.

## Mend the code

**A finding is mended by changing the code.** A lint that seems wrong for one place is most often right about the design: an index that cannot fail is a pattern that was not written, and a long function is two.

**The settings change only for a rule that is wrong for all the code here,** in a pull request that says why, with the reason beside the setting. A threshold is never raised to let one change pass.

**A finding that cannot be mended in its change is listed, with its reason, and never hidden.** [`changing-a-test.md`](../../writing-tests/references/changing-a-test.md) says how an entry is written, and what KNOWN-001 holds of the list.

Held by review, and by KNOWN-001 for the list.

## A suppression, in its one form

**A suppression names its lint and its reason, on the one item where the lint fires,** so that it says why it is there, and fails once it silences nothing.

```rust
#[expect(
    clippy::disallowed_methods,
    reason = "this is the one place that opens the program's output"
)]
fn main() -> std::io::Result<ExitCode> {
```

- `#[expect]`, never `#[allow]`. An `expect` that no lint meets any longer is itself a finding.
- On the item, never for a file with `#![…]`, and never on a `mod`.
- The reason says why this place must do what the lint refuses. "False positive" and "needed" are no reasons.

Exemplar: [`crates/hosts/firstorder/src/main.rs`](../../../../crates/hosts/firstorder/src/main.rs).

**In Rust, and in the YAML of a workflow or a chart, a rule of ours that reads code is turned off for one rule on one line.** ast-grep reads those rules, and a comment of its own lifts one: `// ast-grep-ignore: <RULE>`, on the line above the code, under a line comment whose words say why. In YAML the comment opens with `#`.

```rust
// It reads what this machine holds, which is what it is about.
// ast-grep-ignore: TEST-002.beside
assert!(std::env::var("NO_SUCH_VARIABLE").is_err());
```

In a file of Rust, a workflow or a chart, those words stand in that form alone: a line that holds them in any other, a mention in a doc comment or in a string among them, is a finding. LINTS-002 itself is never turned off, since it holds every other rule's way out. In TypeScript no rule of ours is turned off: a line that holds those words is a finding wherever it stands, since at the end of a line of code they turn off every rule of ours on that line.

Exemplar: [`tools/xtask/planted/rust/LINTS-002/kept.rs`](../../../../tools/xtask/planted/rust/LINTS-002/kept.rs), the one file of that folder that holds no fault.

Held by LINTS-002, with `allow_attributes`, `allow_attributes_without_reason` and `unfulfilled_lint_expectations`. It does not see a suppression that a macro writes.

## The sizes

**A function, a file of code and a folder each have a size that they do not pass,** so that each is read in one sitting. [The index](../SKILL.md#the-rules-each-in-one-line) gives the three numbers, once.

| Of | Counted | Held by |
|---|---|---|
| a function | its lines, without blank lines and comments | `too_many_lines`, whose threshold is in `clippy.toml`, and in TypeScript oxlint's `max-lines-per-function` |
| a file of code | every line, but for blank ones at either end | STRUCT-001, through oxlint's `max-lines` in TypeScript |
| a folder | the files of code of Rust and of TypeScript directly in it, but those that a program writes | STRUCT-006 |

Part by what the pieces are, never to pass: a function into the parts that have names, a file into files that are each named for one thing, a folder into folders of one concept each. [`inside-a-crate.md`](../../architecture/references/inside-a-crate.md) says how a crate is laid out.

## A tool lays out every file

No Rust file is laid out by hand: run `cargo fmt --all`. The settings are [`rustfmt.toml`](../../../../rustfmt.toml).

Held by the check `rustfmt`.

## A rule enters with a fault that it must refuse

**A lint or a rule, but for a [judged one](../../../../tools/AGENTS.md), is added with a planted fault,** code that breaks it and that it must find, so that a rule which finds nothing is not taken for a tree that is clean.

- A lint of the workspace has its fault in a folder of its name, beside [`tools/xtask/planted/rust/SUM-001/`](../../../../tools/xtask/planted/rust/SUM-001/main.rs).
- A rule of ours has a line in [`tools/xtask/rules.toml`](../../../../tools/xtask/rules.toml): what holds, why, the fix, the files that hold it, or a judged rule's scopes, its `case`, and what it does not see.

Held by the tests `every_lint_of_the_workspace_has_a_planted_fault`, `every_rule_names_what_holds_it_and_a_fault_that_it_refuses` and `each_planted_fault_is_refused_by_its_own_rule_alone`.
