---
covers:
  - ui/design-system/components/additions.css
---

# A piece's tile, and an agent at work

Holds how a piece is drawn as a tile, how an agent at work on it shows, and who works it. An addition of this product's, by kinegraph's rule for additions; drawn on the boards `01a-tile-states` and `01b-tile-ways`.

### DS-AGENT-001 A tile holds a key, a title, one line of state and a foot

A tile is a piece's key in mono, its title, its one line of state, and its foot, in this order. Its line of state is the words below its column's name (DS-AGENT-004), which may wrap to two lines and are cut there: in Needs a person, whose word it waits for; in Landing, checks running or merging; in Working, its tag, the agent's newest note, or who took it over; none where it only waits. Its foot is its plan's name, where the board holds more than one plan's pieces, and its age. An agent's note has no length, so the tile is never sized to it: the kit cuts it, keeps its whole text in its title for a pointer and a reader and on the piece's own page, and declares the cut (`data-cut`), so that a render check tells a cut the kit declares from one that is a fault. Anything else opens with the piece. A tile has a least width, the one it is drawn at (`tile-width`, 272 px at a desk, the screen's width on a phone), and a column that holds a tile is never narrower (`column-width`): at that width a working tile's line of state takes two lines at most, and its foot holds its plan's name and its age on one line. The kit holds it: at a desk `k-tile` and `k-column` take it as their least width, whatever the track they stand in. On a board a tile is as wide as its column; the four columns share the board's width, each never narrower than a tile's least width (DS-LIST-001).
**Why:** a tile is read at a glance, among many; detail is one press away (Overview, then area, then item). Four columns of a tile's least width fit a screen of 1440 whole.
**Held by:** the test "the committed boards hold the rules that a reader held" in `ui/tools/tests/canvas.test.ts`: no tile on a board has more than four children, the key, the title, what it is doing and its foot; the render (`render.ts`): at a desk no tile, and no column that holds one, is narrower than its least width, no word of an empty column's strip is wider than the strip, which is never narrower than its token and as wide as its longest word needs, the strips' counts of one board stand on one line, and no text is cut, at its foot or at its end by an ellipsis, but where the kit declares the cut, with plants that show a narrow tile, a strip's wide word, strips' counts at two heights and an undeclared cut caught and a declared one let pass; the rest, a reader.

### DS-AGENT-002 An agent at work shows its lamp and its newest note, and its lamp is steady

While a turn runs, a tile shows the working mark, half lit, blue and steady, and the agent's newest note in its own words (reading the migration); its foot's age runs from when the turn began, in DS-TYPE-005's form. The piece's own page says its checklist under its head, as done of all (3 of 7 steps done). The lamp never flickers as the agent acts, and nothing on the tile moves but the clock and the words. A row of a piece at work carries the same mark and note, after its column's word, and its age, and no more; its spend stands in the piece's own side.
**Why:** a running turn is the normal state; motion would pull the eye to work that needs nothing from a person, away from amber (DS-MOTION-001).
**Held by:** the lint `no-looping-animation`; the rest, a reader.

### DS-AGENT-003 Who: the engineer

A piece that an agent works shows its engineer: a table's row ends with the engineer's initials, and the piece's side says Owner and Engineer by name; a tile says no one. The person answers for the piece, and the agent works it for them. A piece that a person holds shows the person alone. An agent is never drawn alone.
**Why:** a person stays answerable for every piece, and the screen says for whom an agent acts.
**Held by:** the test "the committed boards hold the rules that a reader held" in `ui/tools/tests/canvas.test.ts`: every agent's mark on a board stands beside an engineer's initials, but in the alternative drawn as not chosen; the rest, a reader.

### DS-AGENT-004 In its column a tile does not say its role again

Where a column's head already says its column, a tile in it says the words below the column's name alone. In a table's row, and anywhere outside its column, it says its column's word first: Landing · checks running.
**Why:** one word said once; the column's head carries it for every tile beneath.
**Held by:** a reader.
