A session's lines in segments, and its seal: the rules that redact a line, and a seal's transcript, index and manifest, which nothing overwrites.

The crate `sessions/`, the package `firstorder-sessions`, of the row `mechanisms`, whose [hub](../AGENTS.md) its rules join. It compresses with `ruzstd`, Zstandard in Rust alone, so that the program stays one static binary: the price is its fastest level alone, and a reader slower than the C library's.

## Rules

- **A segment is read whole or not at all, and a line is one of the three kinds or no line,** so that a segment that a hostile or broken writer left is said to be unread, with why, and never read in part as if it were whole: a line that writes a name twice in one object is no line, since one of the two values would be lost. Held by the tests of [`segments.rs`](tests/sessions/segments.rs) and [`lines.rs`](tests/sessions/lines.rs).
- **What a segment opens to is bounded as it opens, before it is held: 64 MiB a segment, a mebibyte a line, and no window wider than a segment,** so that bytes written to open to much more cannot fill the reader's memory. Held by the tests of [`segments.rs`](tests/sessions/segments.rs), each bound on both its sides, and by `a_segment_is_refused_as_it_opens_past_its_bound`, which a check made only once a segment has opened fails.
- **Each rule is written from the form in which the credential's maker publishes it, and every rule of the binary has a made-up credential and a near miss in the tests, put together while they run,** so that a rule blanks what it names and little else, and no file holds a credential that a scan for secrets would take for real. Held by `every_rule_of_the_binary_is_planted` and the tests beside it in [`rules.rs`](tests/sessions/rules.rs).
- **A redaction finds every rule's matches in the text as it was given, and blanks each run of matches that overlap or touch once,** so that a credential beside another, with nothing between them, is blanked whole and no part of its body is left, whatever the rules' order, and a second redaction changes nothing. What it does not blank is a credential that no rule knows, as [`Rules::BINARY`](src/rules.rs) lists, and one that begins more than `Rules::REACH` (256) bytes before the end of a match of its own rule, since a rule's search goes on inside its own match from no further back than that: a JSON web token written against a short one, with nothing between them, whose `eyJ` and header are longer than that, leaves its claims and its signature. Held by `credentials_side_by_side_are_each_blanked_whole`, `a_rules_search_goes_on_inside_its_match_as_far_as_its_reach` and `the_reach_is_counted_back_from_the_end_of_a_match` in [`rules.rs`](tests/sessions/rules.rs), and, for a member's name, by `members_whose_names_redact_alike_are_each_kept` in [`lines.rs`](tests/sessions/lines.rs), with `ten_thousand_names_that_redact_alike_are_each_numbered_once` beside it, which a numbering whose time grows with the square of such names does not end within the runner's limit.
- **A sealing decides and its caller applies: the crate reads and writes no store, and names none,** so that the whole of what a seal writes, in its order, is one value that a test reads. Held by the tests of [`seals/`](tests/sessions/seals/), which apply each sealing to a map.
- **A seal's transcript and index are each named by its own digest, and its manifest, which names them, is written last, only where nothing is at its name, and never replaced,** so that a name holds the same bytes whoever writes it, a seal with no manifest is none, a sealer stopped after any write ends at the same bytes when asked again, and of two sealers at once the manifest that is there names its own transcript and index: a seal once made stands, whatever else is written beside it. Held by `a_sealer_stopped_after_any_write_finishes_with_the_same_bytes`, `of_two_sealers_at_once_the_manifest_there_names_what_is_there` and the tests beside them in [`seals/writes.rs`](tests/sessions/seals/writes.rs).

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/segment.rs`](src/segment.rs): `Segment`, and `Unread`, why one is not read. [`src/line.rs`](src/line.rs): `Line`, `Why` and `NotALine`.
- [`src/rules.rs`](src/rules.rs): `Rule`, `Rules` with `Rules::BINARY` and `Rules::REACH`, and `Unreadable`. [`src/digest.rs`](src/digest.rs): `Digest`.
- [`src/seal/sealing.rs`](src/seal/sealing.rs): `sealing`, `Sealing`, `Found` and `Sealed`. [`src/seal/manifest.rs`](src/seal/manifest.rs): `Manifest`, `Extent`, `Input` and `NotAManifest`. [`src/seal/names.rs`](src/seal/names.rs): `Names`. [`src/seal/session.rs`](src/seal/session.rs) reads a session's segments in order; [`src/seal/index.rs`](src/seal/index.rs) writes its index.

## Language

Owns:

- **session (of lines)**: the lines that one writer leaves as it works, in segments numbered from 1, which its caller names; what a seal is made of. Another sense than the session that [flow](../../../docs/spec/flow.md) owns, which this crate does not know.
- **segment (of a session's lines)**: lines, each ended by a newline, compressed as one Zstandard frame or more, with its number in its session, counted from 1 (`Segment`); `Unread` says why one is not read: unopened, oversized, or a line of it oversized or no line. Another sense than the segment (of a key) that [`objects/`](../../utils/objects/AGENTS.md) owns.
- **line (of a segment)**: one JSON object of one member, `item`, `heartbeat` or `end`, as a stream's lines are published, with no name written twice in one object (`Line`); an end says why the stream ended (`Why`). Another sense than the line (of the log).
- **rule (of redaction)**: a name and a pattern that matches one form of credential, whose match becomes `[redacted:` and the name and `]` (`Rule`). Another sense than a rule of the tools or of the commands.
- **rules**: one set of rules (of redaction), in order, each read once (`Rules`); the binary carries one, `Rules::BINARY`.
- **digest (of the rules)**: the SHA-256 of what a match becomes and of its rules' names and patterns, in order (`Rules::digest`), which any change to the set moves. A set has a digest, never a version.
- **digest**: the SHA-256 of some bytes, in lower-case hexadecimal (`Digest`).
- **seal (of a session)**: its manifest, and the transcript and the index that its manifest names, under one set of rules, each written once; a seal under new rules stands beside the old, a seal with no manifest is none, and a transcript or an index that no manifest names is no part of any seal.
- **name (of a seal)**: after the caller's name for its session and its rules' digest, each followed by `/`, which is its prefix: `manifest.json`, and `transcript-` or `index-` with that object's own digest, then `.jsonl.zst` or `.json` (`Names`). A reader reads the manifest, and has the names of its transcript and its index from it. The caller's name is the caller's to keep fit for its store.
- **transcript (of a seal)**: its session's lines, each redacted and written once, each ended by a newline, as one Zstandard frame of the fastest level.
- **index (of a seal)**: for each segment, in the order of their numbers and then of their digests, the transcript's lines that it holds, from which line and from which byte of the opened transcript, or why it was not read. It places a segment, never a step: a reader by step folds the transcript.
- **manifest (of a seal)**: what a seal is, written last: its rules' digest, its extent, each input segment's number and digest, and the digests of its transcript and its index, as written, by which they are named (`Manifest`); a field it does not know is passed over when read.
- **extent (of a seal)**: how much of its session a seal holds (`Extent`): whole, where every segment was read, numbered from 1 with no gap and none twice, and its one end is its last line; empty, where no segment was found; partial, otherwise.
- **sealing (of a session)**: what to write for its seal, given the names that a listing of its prefix found and the bytes at its manifest's name (`Found`): the transcript and the index, each left out where its name was found, and the manifest (`Sealing`); or sealed already, the same or another (`Sealed`).

Never says: lane; ledger; attempt, turn, card, organisation, agent and host, which are the program's; version, for the digest of the rules.

## Commands

```sh
cargo test --package firstorder-sessions  # the crate's tests
```
