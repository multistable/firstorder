---
covers:
  - ui/design-system/components/kit.css
  - ui/packages/kit/src/state
---

# States

Holds how a piece's role, what it waits on, a station and a step of a pull request's track are drawn. Origin: kinegraph's leaf "Run states" at bf926c90, adapted (`ORIGIN.md`).

### DS-STATE-001 A state is a shape first

Every role, wait, tag that holds turns, station and step of a track has a mark that differs from every other of its set in form or fill, readable in greyscale and to protan and deutan eyes. Colour is the second channel, and a word stands beside every mark. A tile and a row carry a mark only where a person is needed (the amber diamond) or an agent is at work (the working mark), and a failed call or check the bare X; every other state is said in words alone; in a column, the column's head is the word (DS-AGENT-004).
**Why:** WCAG 1.4.1: colour is never the only way.
**Held by:** on the canvas, the test "the committed boards hold the rules that a reader held" in `ui/tools/tests/canvas.test.ts`: each set of `marks.ts`, the roles with the tags, the stations, the steps and the acts, has a distinct glyph for each member; in the product, a reader, until the screenshot test `marks-distinct-without-colour`, of the marks in greyscale and under both simulations.

### DS-STATE-002 A piece's state is its role, and what it waits on

The role is one of nine: intake, waiting for a yes, waiting to start, working, needs a person, awaiting sign-off, landing, done, dropped; a screen says it by its column's word (DS-LIST-001), and done and dropped by what closed. Where the piece waits, what it waits on is the second word, from the closed set of what a piece waits on, in the reader's words: Landing · checks running, Needs a person · Jo Tan's sign-off. The closed set is: the forge's word on a pull request, a check, a fault of the change set, who must merge, a tag that holds it, the organisation's pause; before landing, a slot that is busy, a pool whose runners are silent, money (the piece's, its project's, its way in's, its board's or the organisation's), the model's refusal of the organisation's credential, an installation not in order, a person's answer. A screen writes no other reason. A tag that holds the piece's turns is said in its word: paused, quarantined. A turn that runs now lights its lamp blue; a thing that failed is red. Where a person is needed the mark is the amber diamond.
**Why:** the record states a piece's role and what it waits on apart; one word for both would be the screen's own.
**Held by:** a reader, until the unit test `state-words-exhaustive`, over every role and every reason that the build writes.

### DS-STATE-003 Amber marks and never moves

A tile stands in the column its role folds into, always, and a table grouped by state groups by role. A piece that waits on a person inside another role keeps its column and its group: it carries the amber diamond; in Needs a person it says whose word it waits for ("your sign-off", "Jo Tan's yes"), and in another column its own words, a turn in working that asked its newest note. "Needs a person" is said only of the role of that name. A piece whose turn runs while it waits carries the amber diamond and not the lamp, then the agent's note: "◆ writing the tests". Where the turn that asked has ended, the diamond stays.
**Why:** a person reads the colour first, so the one that asks for them must be the one they see; and a piece that moved column when it asked would leave the role the record holds, and come back when it was answered.
**Held by:** a reader, until the unit test `state-tone-table`.
