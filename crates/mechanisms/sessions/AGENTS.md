A record of lines in segments, and its seal: the rules that redact a line, and a seal's transcript, index and manifest, which nothing overwrites.

The crate `sessions/`, the package `firstorder-sessions`, of the row `mechanisms`, whose [hub](../AGENTS.md) its rules join. It compresses with `ruzstd`, Zstandard in Rust alone, so that the program stays one static binary: the price is its fastest level alone, and a reader slower than the C library's.

## Rules

- **A segment is read whole or not at all, and a line is one of the three kinds or no line,** so that a segment that a hostile or broken writer left is said to be unread, with why, and never read in part as if it were whole. Held by the tests of [`segments.rs`](tests/sessions/segments.rs) and [`lines.rs`](tests/sessions/lines.rs).
- **What a segment opens to is bounded before it is held: 64 MiB a segment, a mebibyte a line, and no window wider than a segment,** so that bytes written to open to much more cannot fill the reader's memory. Held by the tests of [`segments.rs`](tests/sessions/segments.rs), each bound on both its sides.
- **Each rule is written from the form in which the credential's maker publishes it, and every rule of the binary has a made-up credential and a near miss in the tests, put together while they run,** so that a rule blanks what it names and little else, and no file holds a credential that a scan for secrets would take for real. Held by `every_rule_of_the_binary_is_planted` and the tests beside it in [`rules.rs`](tests/sessions/rules.rs).
- **A sealing decides and its caller applies: the crate reads and writes no store, and names none,** so that the whole of what a seal writes, in its order, is one value that a test reads. Held by the tests of [`seals.rs`](tests/sessions/seals.rs), which apply each sealing to a map.
- **The manifest is written last and only where nothing is at its name, and is never replaced,** so that a seal with no manifest is none, a sealer stopped after any write ends at the same bytes when asked again, and a seal once made stands. Held by `a_sealer_stopped_after_any_write_finishes_with_the_same_bytes` and the tests beside it in [`seals.rs`](tests/sessions/seals.rs).

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/segment.rs`](src/segment.rs): `Segment`, and `Unread`, why one is not read. [`src/line.rs`](src/line.rs): `Line`, `Why` and `NotALine`.
- [`src/rules.rs`](src/rules.rs): `Rule`, `Rules` with `Rules::BINARY`, and `Unreadable`. [`src/digest.rs`](src/digest.rs): `Digest`.
- [`src/seal/sealing.rs`](src/seal/sealing.rs): `sealing`, `Sealing`, `Found` and `Sealed`. [`src/seal/manifest.rs`](src/seal/manifest.rs): `Manifest`, `Extent`, `Input` and `NotAManifest`. [`src/seal/names.rs`](src/seal/names.rs): `Names`. [`src/seal/record.rs`](src/seal/record.rs) reads a record's segments in order; [`src/seal/index.rs`](src/seal/index.rs) writes its index.

## Language

Owns:

- **segment (of a record)**: lines, each ended by a newline, compressed as one Zstandard frame or more, with its number in its record, counted from 1 (`Segment`); `Unread` says why one is not read: unopened, oversized, or a line of it oversized or no line. Another sense than the segment (of a key) that [`objects/`](../../utils/objects/AGENTS.md) owns.
- **line (of a segment)**: one JSON object of one member, `item`, `heartbeat` or `end`, as a stream's lines are published (`Line`); an end says why the stream ended (`Why`). Another sense than the line (of the log).
- **rule (of redaction)**: a name and a pattern that matches one kind of credential, whose match becomes `[redacted:` and the name and `]` (`Rule`). Another sense than a rule of the tools or of the commands.
- **rules**: one set of rules (of redaction), in order, each read once (`Rules`); the binary carries one, `Rules::BINARY`.
- **digest (of the rules)**: the SHA-256 of a set's form and its rules' names and patterns (`Rules::digest`), which any change to the set moves. A set has a digest, never a version.
- **digest**: the SHA-256 of some bytes, in lower-case hexadecimal (`Digest`).
- **record (of lines)**: the segments of one record that a caller found, by its name, in the order of their numbers.
- **seal (of a record)**: its transcript, its index and its manifest, under one set of rules, written once; a seal under new rules stands beside the old.
- **name (of a seal)**: the caller's name for its record, its rules' digest, and `transcript.jsonl.zst`, `index.json` or `manifest.json`, joined by `/` (`Names`). The caller's name is the caller's to keep fit for its store.
- **transcript (of a seal)**: a record's lines, each redacted and written once, each ended by a newline, as one Zstandard frame of the fastest level.
- **index (of a seal)**: for each segment, in the order of their numbers, the transcript's lines that it holds, from which line and from which byte of the opened transcript, or why it was not read. It places a segment, never a step: a reader by step folds the transcript.
- **manifest (of a seal)**: its rules' digest, its extent, each input segment's number and digest, and the digests of its transcript and its index, as written (`Manifest`); a field it does not know is passed over when read.
- **extent (of a seal)**: how much of its record a seal holds (`Extent`): whole, where every segment was read, numbered from 1 with no gap and none twice, and its one end is its last line; empty, where no segment was found; partial, otherwise.
- **sealing (of a record)**: what to write for its seal, given what was found at its names (`Sealing`): the transcript and the index, each left out where what is there is its bytes, and the manifest; or sealed already, the same or another (`Sealed`).

Never says: lane; ledger; attempt, turn, card, organisation and session, which are the program's; version, for the digest of the rules.

## Commands

```sh
cargo test --package firstorder-sessions  # the crate's tests
```
