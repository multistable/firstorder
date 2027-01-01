Closed languages and their readers, which know no word of the program.

The row `mechanisms`: `credential-text/`, the forms of credentials and which of them a text holds, in the package `firstorder-credential-text`; `diffs/`, the diffs of git, in the package `firstorder-diffs`; `hidden-text/`, the characters that hide text, in the package `firstorder-hidden-text`; `sessions/`, a session's lines in segments and its seal, in the package `firstorder-sessions`; and `webhooks/`, webhooks as Standard Webhooks states them, in the package `firstorder-webhooks`; each with a hub of its own, which states its rules, its words and its commands, and joins the row's.

## Rules

- **A mechanism imports nothing of the workspace but `utils`, and takes no type of `wire`:** its words and its types are its own, so that any part may use it and it changes for no part's reason. Held by MAP-001.
- **A mechanism reads its language as that language's own tool reads it, byte for byte, where that tool is the source:** a diff is bytes, never text, and a patch id is what `git patch-id` prints, so that the program and git never disagree about one input. Held by the tests of `diffs/`, whose expected values git printed.

## Map

<!-- begin generated map -->
- [`credential-text/`](credential-text/AGENTS.md): credentials in a text: which of a closed list of forms a text holds, and where, told by its characters alone.
- [`diffs/`](diffs/AGENTS.md): the diffs of git, read as git reads them. Today, a diff's two patch ids.
- [`hidden-text/`](hidden-text/AGENTS.md): text that a reader does not see: the characters that change what a text says without showing themselves, which a person reading it on a screen would not see.
- [`sessions/`](sessions/AGENTS.md): A session's lines in segments, and its seal: the rules that redact a line, and a seal's transcript, index and manifest, which nothing overwrites.
- [`webhooks/`](webhooks/AGENTS.md): webhooks as Standard Webhooks states them. Today the crate is empty.
<!-- end generated map -->

## Language

Owns: no word.

Never says: lane; ledger.
