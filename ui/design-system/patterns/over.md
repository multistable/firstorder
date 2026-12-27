---
covers:
  - ui/design-system/components/additions.css
---

# Over the page

Holds what stands over a page: the overlay, which a phone draws as a sheet, an entry of a list in it, an act previewed, and an open chooser. An addition of this product's, by kinegraph's rule for additions; drawn on the board `14-over-the-page`.

### DS-OVER-001 Search's sheet hangs from its field, and fills a phone

Search open at a desk is the bar's own field, holding what was typed, and what it found hangs from it over the page in the system's sheet (`k-sheet`), with no title, no grip and no second field; the page beneath stays as it was. On a phone the same part is the page's whole body, with its grip and its field, and runs to the screen's foot (`k-sheet-foot`).
**Why:** two names for one thing would draw it twice; a phone's side panel becomes a sheet (the rule for phones).
**Held by:** a reader.

### DS-OVER-002 An entry: a match, a plan's piece, a revision's change

An entry of a list (`k-entry`) is its key or name and its words, its mark's place kept empty, and its state in a word at its end. A search finds pieces (their column's word at the end), plans and projects, each group under its caption. A search's match bolds and underlines what matched (`k-entry-hit`); the entry in focus has a 4 px edge (`k-entry--selected`), and Enter opens it. Nothing found is one quiet line.
**Why:** one row for what a search, a plan and a revision list, read the same way.
**Held by:** a reader.

### DS-OVER-003 An act is previewed before it is confirmed

An act that DS-KIT-006 names shows its second step (`k-preview`), dashed until it is taken: what it does, in one sentence in bold; the box for a reason, where one is taken; then the act in the confirmation's red and Cancel. It has no key. A preview stands where its act was taken, inline; on a phone, an act taken from a sheet previews in that sheet (DS-OVER-001).
**Why:** a destructive act is seen before it is taken, as the command line's dry run shows it.
**Held by:** a reader, until the end-to-end test `preview-then-confirm`.

### DS-OVER-004 A small menu over the page

A small menu (`k-chooser`) floats under the press that opened it, at its start edge or its end edge, over the page, which it moves not, and draws no veil (`k-floats`). A menu of acts and facts (the person's, a piece's More) ticks nothing; its facts may stand at its head as one block with a rule under it (`k-menu-head`). A menu of choices (a project's plan filter) ticks the one in force (a bare tick, never the checklist's filled ring) and sets it in bold. Each entry is a target of the control's size.
**Why:** a choice is read with its alternatives, and made by keyboard.
**Held by:** a reader.
