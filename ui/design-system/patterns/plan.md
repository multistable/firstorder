---
covers:
  - ui/design-system/components/additions.css
---

# A plan's pieces, its milestones, and two revisions

Holds the marks of a plan's pieces and milestones, and how two revisions of a plan are compared. An addition of this product's, by kinegraph's rule for additions; drawn on the board `15-plans`.

### DS-PLAN-001 A plan's piece has a mark for each of its six states

A plan's piece is coarse (a dashed triangle), ready (a hollow triangle), cut (half filled, its piece's key beside), landed (filled), closed (a triangle with a cross) or dropped (a struck triangle). Triangles, so that a plan's piece is never taken for a piece's role, a square.
**Why:** a plan's piece and the piece cut from it have states of their own (DS-STATE-001).
**Held by:** the test "the committed boards hold the rules that a reader held" in `ui/tools/tests/canvas.test.ts`.

### DS-PLAN-002 A milestone has a mark for each of its five states

A milestone is a flag on an ink pole: pending (hollow), due (hollow, with the amber diamond beneath it by the pole, for its signer), passed (filled), rejected (crossed) or not needed (dashed). Each reads apart in greyscale and at `mark-small`: due is never a filled flag.
**Why:** a milestone due waits for a person, and only that one is amber; a due flag read as passed would say that it is signed.
**Held by:** the test "the committed boards hold the rules that a reader held" in `ui/tools/tests/canvas.test.ts`.

### DS-PLAN-003 A revision is an ask, its changes under it

A new revision stands at the foot of its plan's stream as an ask (DS-ATTN-001), "Revision 4 · your acceptance", with Accept and Ask for changes; under its line of why it lists what it changes, a line each, a plus for what it adds and a minus for what it drops, a piece by its key and title, a milestone by its word. A piece already cut is never rewritten in the plan.
**Why:** a person accepts a revision by what it changes, not by reading both whole.
**Held by:** a reader.
