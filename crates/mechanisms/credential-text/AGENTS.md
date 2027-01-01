Credentials in a text: which of a closed list of forms a text holds, and where, told by its characters alone.

The crate `credential-text/`, the package `firstorder-credential-text`, of the row `mechanisms`, whose [hub](../AGENTS.md) its rules join. Board asks it of the texts of a command and of its key, and, for flow, of what a report says that a turn does.

## Rules

- **`Form` is the one list of the forms by which a text is refused, and each is written from what the credential's maker, or its standard, publishes, or, where neither says, from what its credentials are known to be,** so that what is found is a credential and seldom anything else. Each form has a made-up credential and one a letter short of it in the tests, put together while they run, so that no file holds one that a scan for secrets would take for real. Held by `each_form_is_found_at_its_place_and_one_a_letter_short_is_not` and the tests beside it in [`forms.rs`](tests/credential-text/forms.rs).
- **It finds too little rather than too much, since a find refuses somebody's words:** a beginning before `…`, a stand-in, a digest, an encoded file and a word that only holds an opening are no finds. So a model vendor's key and a cloud's id are asked for only where no letter that would make them part of a longer word stands right before them, and a letter or a digit that ends an escape, as `%3D` or `\n`, makes none. One honest text is found all the same, since what stands between the lines of a private key is not looked at: one that quotes the line that opens such a key and holds, after it, a run of 64 letters of base64 that is something else, as a SHA-256 is. The rules (of redaction) of [`sessions/`](../sessions/AGENTS.md) blank a transcript, which nobody has to send again, and they know more forms: each keeps a list of its own, since neither imports the other, and that a whole credential of each form here is blanked too is held where both are seen, by the host's test `what_a_command_is_refused_for_is_blanked_in_a_transcript_too`. Held by the tests of [`honest.rs`](tests/credential-text/honest.rs).
- **It tells a find by its form and its place, and gives no character of it back,** so that no caller writes one where it says what it found. Held by the type `Found`.
- **Its time grows with the text's length, and not faster, whatever the text holds,** since the text is a stranger's. Held by the tests of [`slow.rs`](tests/credential-text/slow.rs), which a reading that looks at one run of letters again at each opening in it does not end within the runner's limit.

## Language

Owns:

- **form (of a credential)**: how the credentials of one maker, or of one standard, are written, by which a text that holds one is known (`Form`): a token of GitHub's, short, lent to an app or fine-grained; the id of an access key of AWS's; a key of Anthropic's or of `OpenAI`'s; a private key, armoured as PEM; and a signed JSON web token. That is the list. No other credential is found: a password, a cloud's secret key, a key of any other maker, a private key whose lines were broken again at fewer than 64 letters, and a credential that is encoded, spread over two texts, or cut, by a space or a line, where its form has none. The program's own tokens are no word of this crate's: board knows them.
- **find (of a credential)**: a credential that a text holds, by its form and the places of its first and its last character, counted from 1 (`Found`). It says how the text reads, and never that the credential still opens anything.
- **stand-in (for a credential)**: what is written in a credential's place with its opening and its length, and with fewer than eight different letters, as a row of `x`. It is no find.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-credential-text  # the crate's tests
```
