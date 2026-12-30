---
covers:
  - ui/design-system/foundations/tokens.json
  - ui/design-system/fonts
---

# Type

Holds the three open faces, the scale, and how ids, values and instants are written. Origin: kinegraph's leaf of the same name at bf926c90, adapted (`ORIGIN.md`).

### DS-TYPE-001 11 px is the floor, for captions alone

Engraved captions and a tile's live line are 11 px; every other text is 12 px or more. A size comes from the type scale of `tokens.json`.
**Why:** dense pages stay readable.
**Held by:** the lint `type-floor`, over every stylesheet: no size under 11 px written in px, in `font-size` or as the size of `font`; the rest, a reader; on a board, the test "a colour, a face or a size of a board's own is refused" in `ui/tools/tests/values.test.ts`; in `tokens.json`, the test "a field that the schema refuses is said once, at its path" in `ui/tools/tests/schema.test.ts`; that 11 px is for captions and live lines alone, a reader.

### DS-TYPE-002 Three open faces, served by the program

Saira Condensed for the system's own headings, B612 for sentences, captions and buttons, Azeret Mono for ids, values and readouts; all three under the SIL Open Font License 1.1. The program serves their files, unmodified, with their licences; the page asks no font host. Saira carries the reserved font name "Saira", so its file ships exactly as published, never subset or renamed.
**Why:** open fonts only, and no request leaves for a third party.
**Held by:** the test "each face has its file and its open licence, and the sheet carries both" in `ui/tools/tests/sheet.test.ts`; that the page makes no outside request, a reader, until the unit test `fonts-open-and-served`.

### DS-TYPE-003 Ids and values stay as written

Keys of pieces and plans, repositories, branches, commits, pull requests' numbers, commands, kinds, tags and digests are mono everywhere, inside a sentence and a link too (`k-mono` keeps the sentence's size), never upper-cased, translated or reworded: a command is never written in a caption. A digest is shortened in its middle (`sha256:3b9e…41c0`), whole on focus and on copy; a branch's long name is cut in its middle too. No other id is cut: a column is as wide as its ids, or the id wraps. A role keeps its spelling on a readout too. Mono text never joins letters (`font-variant-ligatures: none`, and the face's own `liga` and `calt` off): the mono face draws "fi" as one glyph with a dotless i, and "firstorder" holds the pair.
**Why:** an id retyped from a screen must match, and a joined pair is not the letters it stands for.
**Held by:** the render (`ui/tools/render.ts`), which finds any text in the mono face whose letters may join, with its plant; drawn on the board `11-links`; the rest, a reader, until the unit test `values-as-written`, of the shortener and of the parts that show a value.

### DS-TYPE-004 Captions are engraved

The names of fields, panels and columns are the `caption` style: B612 bold, 11 px, upper case, 0.14 em apart, muted. A value is never engraved.
**Why:** the instrument's voice, kept to names.
**Held by:** a reader, until the unit test `caption-part`: every field, panel and column head names its caption through the kit.

### DS-TYPE-005 Instants in the organisation's zone, said once

Instants are in the organisation's time zone: today's as 09:02:15, an older one as 18 Dec 09:02, with the zone said once, in the screen's frame and in each table's head, and the whole instant with its offset on focus. Durations read 2 h 14 min, 41 s, 0.4 s. A figure and its unit are one word, never broken across a line: "22 h 20 min", "$1,960 of $3,000", "7 of 12", "4.2%", "18 Dec 16:40", a day and its time in every month; the kit's parts keep each whole, by no-break spaces, from one pattern that the render reads too. No line opens with a bare "·": the kit's separator holds to the word before it, by a no-break space before its dot. A running clock moves each second under a minute and each minute after, and stops while its list is paused. An age is a duration, drawn against its range. No time that changes as it is read ("2 hours ago").
**Why:** an organisation's people read one clock, the zone that its routines run in; a zone guessed per person splits it.
**Held by:** on the canvas, the test "the committed boards hold the rules that a reader held" in `ui/tools/tests/canvas.test.ts`: each frame of a board says its zone exactly once; the render (`render.ts`): no figure and its unit stand on two lines, no id (a key, a number or a handle anywhere, a name with its hyphens in any mono face that carries ids, or any id the kit holds in `k-mono`) stands on two lines, and no line opens with a bare "·", with plants that show a duration, a day in March, a key, an id, a name in the small mono face, a command's key, a terminal's head's name and a separator caught; in the product, a reader, until the unit test `instants-in-the-zone`, of the formatters.
