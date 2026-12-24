A record of lines in segments, and its seal: the rules that redact a line, and a seal's transcript, index and manifest, which nothing overwrites.

The crate `sessions/`, the package `firstorder-sessions`, of the row `mechanisms`, whose [hub](../AGENTS.md) its rules join. It compresses with `ruzstd`, Zstandard in Rust alone, so that the program stays one static binary: the price is its fastest level alone, and a reader slower than the C library's.

## Rules

- **A segment is read whole or not at all, and a line is one of the three kinds or no line,** so that a segment that a hostile or broken writer left is said to be unread, with why, and never read in part as if it were whole. Held by the tests of [`segments.rs`](tests/sessions/segments.rs) and [`lines.rs`](tests/sessions/lines.rs).
- **What a segment opens to is bounded before it is held: 64 MiB a segment, a mebibyte a line, and no window wider than a segment,** so that bytes written to open to much more cannot fill the reader's memory. Held by the tests of [`segments.rs`](tests/sessions/segments.rs), each bound on both its sides.
- **Each rule is written from the form in which the credential's maker publishes it, and every rule of the binary has a made-up credential and a near miss in the tests, put together while they run,** so that a rule blanks what it names and little else, and no file holds a credential that a scan for secrets would take for real. Held by `every_rule_of_the_binary_is_planted` and the tests beside it in [`rules.rs`](tests/sessions/rules.rs).

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/segment.rs`](src/segment.rs): `Segment`, and `Unread`, why one is not read. [`src/line.rs`](src/line.rs): `Line`, `Why` and `NotALine`.
- [`src/rules.rs`](src/rules.rs): `Rule`, `Rules` with `Rules::BINARY`, and `Unreadable`. [`src/digest.rs`](src/digest.rs): `Digest`.

## Language

Owns:

- **segment (of a record)**: lines, each ended by a newline, compressed as one Zstandard frame or more, with its number in its record, counted from 1 (`Segment`); `Unread` says why one is not read: unopened, oversized, or a line of it oversized or no line. Another sense than the segment (of a key) that [`objects/`](../../utils/objects/AGENTS.md) owns.
- **line (of a segment)**: one JSON object of one member, `item`, `heartbeat` or `end`, as a stream's lines are published (`Line`); an end says why the stream ended (`Why`). Another sense than the line (of the log).
- **rule (of redaction)**: a name and a pattern that matches one kind of credential, whose match becomes `[redacted:` and the name and `]` (`Rule`). Another sense than a rule of the tools or of the commands.
- **rules**: one set of rules (of redaction), in order, each read once (`Rules`); the binary carries one, `Rules::BINARY`.
- **digest (of the rules)**: the SHA-256 of a set's form and its rules' names and patterns (`Rules::digest`), which any change to the set moves. A set has a digest, never a version.
- **digest**: the SHA-256 of some bytes, in lower-case hexadecimal (`Digest`).

Never says: lane; ledger; attempt, turn, card, organisation and session, which are the program's; version, for the digest of the rules.

## Commands

```sh
cargo test --package firstorder-sessions  # the crate's tests
```
