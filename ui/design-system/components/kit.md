---
covers:
  - ui/design-system/components/kit.css
  - ui/design-system/components/additions.css
---

# Components

Holds the kit's parts that carry a design rule: an act that stops work, an act that is off, a refusal, readouts, the dial, an act previewed, and an act sent then confirmed. Every part is a `k-` class of `firstorder.css`: kinegraph's in `kit.css`, and this product's additions in `additions.css`, drawn on the additions' canvas. Origin: kinegraph's leaf of the same name at bf926c90, adapted (`ORIGIN.md`).

### DS-KIT-001 An act that stops work says first what it stops

Stop, and the pause of the whole organisation, take two moves: the act opens one sentence that says what stops and what brings it back, and there the act is pressed. Esc closes it. Neither has a shortcut of one key.
**Why:** stopping a turn loses its work in flight, and the organisation's pause stops every turn at once; on a phone each of the two moves is a target of 44 (DS-SHAPE-004).
**Held by:** a reader, until the end-to-end test `stop-says-what-it-stops`.

### DS-KIT-002 An act the role does not hold is off, and says why

It stays in its place, off, with its reason beneath it: "Your role, member, does not hold stop." The pause of the whole organisation and its Resume are drawn for an admin alone, since they stand on every page: whoever is none sees that the organisation is paused, by whom and since when.
**Why:** a hidden act is a question; a reason is an answer (access's page).
**Held by:** a reader, until the unit test `off-says-why`, over the permissions table.

### DS-KIT-003 A refusal is shown as the program wrote it

A refusal shows its message, its code and class in mono, its next action as the next move, or that a person answers, and its details beneath. The screen adds no words of its own. A refusal of class `transient` or `bug` is drawn as a failure; any other is not. In a list, a refusal takes the place of the item's own line, with no box: its message, what to do next, and its code in small mono.
**Why:** one wording, owned by the program: a refusal's code and message are fixed, and what varies has a key.
**Held by:** the test "a refusal says no more than it was given, and a failure is drawn as one" in `ui/packages/kit/tests/refusal.test.tsx`, of its message, its code and class, and which is drawn as a failure; its next action, its details and a refusal in a list, a reader, until the unit test `refusal-as-written`.

### DS-KIT-004 A readout is a dark plate

A figure that a page gives a plate of its own stands in 34 px mono on it, dark in both themes; one that waits for a person lights amber above 0. No page of the first release draws one: a piece's and a plan's head say their facts in one quiet line.
**Why:** a display reads as one in light and dark.
**Held by:** the test "a readout's plate is darker than its figures, in both themes" in `ui/tools/tests/contrast.test.ts`; the test "every text pair holds 4.5 : 1 in both themes" in `ui/tools/tests/contrast.test.ts`; that a readout is drawn on the plate, a reader, until the unit test `readout-plate`.

### DS-KIT-005 The dial is decoration

The dial beside the tabs echoes the selected tab and is hidden from assistive technology; the tabs are the control.
**Why:** the instrument's charm, without a second control.
**Held by:** a reader, until the accessibility test `dial-is-decor`.

### DS-KIT-006 Any other destructive act previews, then confirms

A destructive act is one that no single act can undo: a restart, which loses what its session holds, and a decline of a plan, which closes its pieces at once. Such an act, other than Stop and the organisation's pause, and the close of a piece and the removal of a member, first shows what it will do, where it was pressed: one sentence, a box for a reason where one is taken, then the act in the red that a confirmation carries, which takes it, and Cancel; it has no key.
**Why:** an act that ends work is seen before it is taken; a guard for every one of them would wear the guard out; and an act called irreversible that is not teaches a person to stop reading the word.
**Held by:** a reader, until the end-to-end test `preview-then-confirm`.

### DS-KIT-007 An act shows at once as sending, then as confirmed

A person's act is drawn at once where it was taken, marked sending, with a dashed edge, a square with three dots in it and the word; when the feed brings the line that records it, the mark settles and says confirmed, in `motion-state`, once. A refusal replaces it, as DS-KIT-003 draws one.
**Why:** a person sees that the act was taken, and the record, not the screen, says that it holds.
**Held by:** a reader, until the end-to-end test `sending-then-confirmed`.

### DS-KIT-008 A link is ink, with a hair underline

A link is an address in words: a piece's key, a plan's name, a pull request, a page of settings. It is ink, never the browser's blue, with a hair underline in `link-line` at rest that thickens to ink under the pointer; visited is the same, and focus is the ink ring (DS-KEYS-001). Where the reader already stands, it is no link: bold, no underline, and no press. On a banner it takes the banner's ink. On a phone a link that stands alone is a target of 44 by 44 px (DS-SHAPE-004); a link inside a sentence keeps the sentence's line, as WCAG 2.5.8 allows, and so does one that is itself a line of a list, an ask's name or a trail. A link goes somewhere and never acts: an act is a button. A press that only unfolds or opens something where it stands is a button too, drawn as a link: the same ink, the same underline and the same target.
**Why:** a link must be found without colour (WCAG 1.4.1, the underline carries it); blue would be a fourth signal colour beside amber, blue for running and red; and a link that acts hides an act from its preview.
**Held by:** the test "every text pair holds 4.5 : 1 in both themes" in `ui/tools/tests/contrast.test.ts`, of `link-ink` against the ground and the surface; the test "every mark that a person needs holds 3 : 1 in both themes" in `ui/tools/tests/contrast.test.ts`, of `link-line`; the rest, a reader. Drawn on the board `11-links`.

### DS-KIT-009 A block of mono text wraps

A command, a query or an address that is read as written stands in a block of mono text (`k-code`) on the sunk ground; it wraps at its edge and never scrolls sideways, and it may be copied whole. A command's flag stands whole and with its value (`k-code-flag`), so a line breaks before `--org`, never after its hyphens or between it and its value; each id among its other words stands whole too (`k-mono`), so a line breaks before `OR-142`, never at its hyphen.
**Why:** a query cut at the edge hides its condition; on a phone a sideways scroll is lost.
**Held by:** a reader, and the render's check that no element passes its frame's edge, in `ui/tools/render.ts`. Drawn on the board `16-objects-and-reach`.

### DS-KIT-010 What a manager manages carries its lock

An object that a manager manages (a repository's settings, a policy written in another repository) carries a lock and the manager's name (`k-lock`). Its edits are off and say where to change it (DS-KIT-002); reading and Export stay.
**Why:** an edit here would be undone by the manager's next run.
**Held by:** a reader. Drawn on the board `16-objects-and-reach`.

### DS-KIT-011 A control of two says which side is pressed at a glance

Two ways of one view, such as Board and Table, are one control of two (`k-two`), never two buttons: its pressed side is filled in ink with a tick, the other open, inside one ink edge; each side is a target of the control's size, 44 on a phone.
**Why:** four buttons of two kinds in a row could not be told apart; a pressed side read by its fill and its tick needs no colour.
**Held by:** a reader. Drawn on the boards `02-columns`, `03-group-head` and `16-objects-and-reach`.
