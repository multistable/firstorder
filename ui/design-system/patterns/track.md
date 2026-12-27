---
covers:
  - ui/design-system/components/additions.css
---

# A piece's pull requests

Holds how a piece's change is drawn across its repositories: the change's own row, then one track for each pull request. An addition of this product's, by kinegraph's rule for additions; drawn on the board `07-pull-requests`, and what closed on `17-what-closed`. The view is named Pull requests, never Delivery, which is the board's word for what arrives from a provider.

### DS-TRACK-001 The change's row holds its reads and its sign-off, once

A piece's change heads its pull requests with a row of its own: its revision, each read with who read it and when, and its sign-off, signed with who and when, or awaiting sign-off, amber, with its wait. The reads and the sign-off belong to the whole change, so no pull request's track repeats them.
**Why:** a person signs off a change, not one repository's part of it; said once, it cannot disagree with itself.
**Held by:** a reader.

### DS-TRACK-002 One track for each repository, in landing order

Beneath the change's row, one track for each pull request, in the order in which their repositories land, holds what the forge saw of it, in turn: opened; each round of checks, green or red; merged or closed; where it was deployed; reverted. Each step is a mark and a word with its instant, whole on its line where it fits; where it does not, it wraps before its instant, which is one word (DS-TYPE-005), and never runs past its own rule; a round of checks that runs now is ink, a square with an open arc, never the blue half square of an agent at work, since blue is a turn's alone (DS-COLOUR-002); a red round is red.
**Why:** a piece's pull requests are the record of what it delivered; one track for each keeps two repositories' rounds apart.
**Held by:** a reader.

### DS-TRACK-003 A pull request that another replaced is drawn as gone

A pull request that was closed and replaced keeps its track, struck and muted, and names the one that replaced it. Nothing of the record is removed from the screen.
**Why:** the record keeps what happened; a closed pull request explains a second one.
**Held by:** a reader.

### DS-TRACK-004 A track says who opened it and who pushed, and asks of a pull request that names the piece

A track's steps say who took them: who opened the pull request and who pushed to it, and who reverted it (reverted in #96, by RK), an agent's step said for its engineer (the build agent, for AM), a person's by their initials. A pull request whose text names this piece, where its author does not work the piece or the project does not reach its repository, is asked of the piece's engineer under its track (`k-track-ask`): the amber diamond, "Is this pull request OR-142's?" in amber, and two quiet answers, Link it and Not this piece. Neither is recommended, none is taken by default, and only Link it links it; the screen never names the ask. A pull request that names no piece stands under no piece.
**Why:** a push from someone outside the piece changes what is reviewed; a pull request that is not trusted is linked by a person or not at all, and the ask waits for one, so it is amber (DS-COLOUR-001).
**Held by:** a reader. Drawn on the board `16-objects-and-reach`.

### DS-TRACK-005 What closed is one record, a line for each close and each revert, drawn by one part

What closed is the record of what was delivered, and every page that lists it draws one part (`k-outcomes`): a project's, a plan's and a piece's. A piece's close is one line (`k-outcome`), newest first, with no mark, its place kept: a line that landed says nothing of how it closed, any other says how in its bold word (answered, dropped, reverted); what closed, the piece's key and title (on the piece's own page the change instead); then the pull requests whose merge it is, each its repository and number, in as many repositories as the change spans ("orchard-api #398 · orchard-web #93"); who closed it, where a person did ("by Rui Kato"); and when, its day and time, in a column of one width at the line's right, under the words on a phone. A revert reopens its piece inside the reopen window, and is a line of its own: its pull request is the one that reverted ("orchard-web #96"), and its words name what it reverts by that landing's pull request and time ("reverts orchard-web #95, its landing of 18 Dec 16:40"); where no pull request reverted (a person's push to main), the line has none, keeps the fold's place, and says who reverted and when. The close it reverts keeps its line: nothing is removed. The whole line is the press that unfolds its pull requests, its chevron a plain mark with no border; a line with no pull request opens nothing, and keeps the fold's place. On a phone its key and title are one line, cut. A list of them has no caption, since its days say its order. How much closed is held once, each plan's pieces done and dropped and its landings reverted, and those outside any plan; a plan's progress to its milestone, the board's quiet link (DS-LIST-001) and each record's length are worked out from it, so that they agree wherever they stand. "What closed" is the part's name in the design system alone: a screen's view is named Delivered.
**Why:** it is the official timeline of what was delivered, every pull request of each unit of work; drawn three ways, one record reads differently by the page it is opened from, and a builder builds three lists. The pull request that reverted is one of the unit's, and is what changed the main branch. A caption that counted its lines would count a revert and the landing it undid as closed, and say "closed" over an open piece.
**Held by:** on the canvas, the test "the committed boards hold the rules that a reader held" in `ui/tools/tests/canvas.test.ts`: every close told is the record's, and every count of what closed, the quiet line's, a plan's progress and a record's lines with its "and N more", is the one worked out from its plans' counts; the rest, a reader. Built of the step's and the roles' marks, the group's fold and the tracks; drawn on the board `17-what-closed`.
