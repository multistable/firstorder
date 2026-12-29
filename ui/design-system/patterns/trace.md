---
covers:
  - ui/design-system/components/additions.css
---

# The trace

Holds how a piece's trace is drawn: one timeline of typed events for every session and turn of the piece, live at its tail. An addition of this product's, by kinegraph's rule for additions; drawn on the boards `12a-trace` and `12b-trace-follow`.

### DS-TRACE-001 One line for each event, the agent's notes its spine

Each event is one line (`k-event`): a mark only on a failure, the bare X, or on the live line, the working mark (`k-event--running`), its place kept empty else; its words, a verb in bold and its object, which wrap where they are longer than the line; its time. Detail opens in place (`k-event-open`): a command's terminal and its difference, with no foot. In Activity the agent's notes are its lines, the live one with the working mark; on the trace each note is a head in bold (`k-event--note`), with a plain chevron where the calls it made stand folded beneath it (`k-event-fold`). Calls of one kind in a row are one line: read 7 files. A thought is its first words, dimmed and cut at its line, whole in its title (`k-event--thinking`). A command says whether it passed or failed and how long it took, in words; one that failed carries the bare X and stays ink (`k-event--failed`), since a call that fails inside a turn is not the piece failing (DS-COLOUR-002).
**Why:** a timeline read at a glance says what the agent did, not every byte it emitted.
**Held by:** a reader, until the unit test `trace-outline`, with the shared vectors of `piece trace --outline`; on the canvas, the render (`render.ts`): on a phone a step's foot holds each fact on a line of its own, with a plant that shows one caught.

### DS-TRACE-002 The trace is one timeline, the piece's

The trace is the piece's, not a turn's: one timeline, with no line where a turn or a session begins or ends; each line says its time.
**Why:** an owner follows the piece; where a turn began is read without leaving it.
**Held by:** a reader.

### DS-TRACE-003 Output is a block, never a wall

A command's output is a terminal block (`k-terminal`), on a plate in both themes: its command and its exit at its head (running, exit 0, exit 1 · failed, in words), its last lines, which wrap, and the rest on demand.
**Why:** the last lines say what happened; the rest is one press away.
**Held by:** the test "every text pair holds 4.5 : 1 in both themes" in `ui/tools/tests/contrast.test.ts`, of `terminal-ink` and `terminal-muted` on `terminal-fill`; the rest, a reader.

### DS-TRACE-004 Changes first

The files changed so far stand at the head of the trace (`k-files`), each with its lines added and removed; each difference is folded into the timeline where it was made (`k-diff`). A line added has a solid 2 px edge and a plus, a line removed a dashed edge, muted ink and a minus: never green and red.
**Why:** what changed is what an owner reads first; red is a failure (DS-COLOUR-001).
**Held by:** a reader.

### DS-TRACE-005 The checklist folds under the piece's head

The agent's checklist stands under the piece's head, folded: after its line of state, how many steps are done of all ("3 of 7 steps done") and a plain chevron; open, each entry a line (`k-check`): done with a tick, muted; doing with the working mark; pending plain, an unseen tick holding its place.
**Why:** where the work stands is read without scrolling the timeline.
**Held by:** the test "the committed boards hold the rules that a reader held" in `ui/tools/tests/canvas.test.ts`, of the checklist's three marks; the rest, a reader.

### DS-TRACE-006 Follow lets go when the reader scrolls up

The trace follows its tail, and says Live, a quiet word; it lets go when the reader opens a line or scrolls up, says how many lines came since ("14 new lines"), and offers Back to live, as quiet link text. The page carries no other keep control (DS-COND-004). The comment box is docked under the timeline (DS-COMMENT-001).
**Why:** a reader reading back is never pulled away; the way back is one press.
**Held by:** a reader, until the end-to-end test `follow-lets-go`.

### DS-TRACE-007 A past is replayed by its turns

An ended turn, or a piece's whole past, is replayed in the same view; its scrubber (`k-scrubber`) is marked at each turn, a session's mark heavier, and its head is a target of 44 on a phone. An event's address is the same live and after.
**Why:** a turn is the unit an owner looks back for.
**Held by:** a reader.

### DS-TRACE-008 The trace's own marks

A retry, a refusal, a repeat and a silence each have a shape of their own, in ink, in the icon's place: a ring with an arrow, an octagon with a bar, two squares, an hourglass. A refusal is the model's own, read from its result's stop reason; the program's refusals are DS-KIT-003's. None is amber, which needs a person, nor red, which failed, and none takes the 4 px edge, which is a selected row's (DS-SHAPE-001). From the trace on, a row of a piece at work carries the mark that something is off beside its five things (DS-AGENT-002).
**Why:** what is off in a run is seen without reading each line, and is not taken for a failure.
**Held by:** the test "the committed boards hold the rules that a reader held" in `ui/tools/tests/canvas.test.ts`.
