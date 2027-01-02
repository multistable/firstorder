Text that a reader does not see: the characters that change what a text says without showing themselves, which a person reading it on a screen would not see.

The crate `hidden-text/`, the package `firstorder-hidden-text`, of the row `mechanisms`, whose [hub](../AGENTS.md) its rules join. Landing asks it of a change's files, board of the texts of a card and of a board's name, and flow to leave it out of what a turn is told.

## Rules

- **`HIDDEN` is the one list of the characters that hide text, and every part that asks reads it here,** so that no two parts judge one text two ways. That the list is the word below, and no more, is held by the test `the_characters_that_hide_text_are_those_named_and_no_other`; that no part of the program keeps a second, by review. The app keeps one for its pages, which call no Rust, and `ui/app/tests/hidden.test.ts` holds it equal to this, range by range.
- **A text is judged by its characters alone, whatever its language and whoever wrote it,** so that no one's word lets a character through. Some honest text is therefore found to hide something: Persian, which is spelled with the zero-width non-joiner; Hebrew and Arabic text that holds a direction mark; the flags of England, Scotland and Wales, which are written in tag characters; and a Chinese or Japanese character whose form a supplementary variation selector chooses. A person is shown such text as it was given. A turn is told it changed, since it is told every text without what is on the list: a Persian word may then read as another, and each of the three flags is a plain black one. Held by the same test.

## Language

Owns:

- **hidden text**: a character that changes what a text says without showing itself, so that a person reading the text on a screen does not see it: a bidirectional control, which reorders what is shown; the zero-width space, the zero-width non-joiner or the word joiner; a byte-order mark; a tag character; or a supplementary variation selector. The zero-width joiner and the two variation selectors of emoji are not hidden text, since ordinary text holds them. Nor are these, which also show nothing, or may: the control characters; the soft hyphen, U+00AD; the grapheme joiner, U+034F; the Hangul fillers, U+115F, U+1160, U+3164 and U+FFA0; Mongolian's format controls, U+180B to U+180F; the invisible operators, U+2061 to U+2064; the deprecated format controls, U+206A to U+206F; the blank Braille pattern, U+2800; the other variation selectors, U+FE00 to U+FE0D; and the annotation controls, U+FFF9 to U+FFFB. It is another word than board's **hidden (of a board)**. `HIDDEN`, `hides`.
- **leave out (hidden text)**: to give a text without its hidden text, every other character as it stands. `without`.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-hidden-text  # the crate's tests
```
