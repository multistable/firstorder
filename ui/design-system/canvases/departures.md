---
covers:
  - ui/design-system/components/kit.css
  - ui/design-system/components/additions.css
---

# Where the kit, the additions and a board depart from the design rules

Holds places where the kit, as signed off in kinegraph at bf926c90 and as copied here, departs from a design rule: the kit's lengths, from DS-SHAPE-001. It holds too where the additions depart from one, and which board draws earlier forms of two. The design rule stands, and so does the kit as signed off, until a change to it is signed off: none is mended here. Origin: kinegraph's leaf of the same name at bf926c90, less what it said of the graph's parts and of kinegraph's own canvases, which stay behind (`ORIGIN.md`). The additions write every length by a design token. They depart from a design rule in the places listed below.

## The kit's lengths, from DS-SHAPE-001

DS-SHAPE-001 takes each space from the 8 px unit, in steps of 4 to 64 px, and each line from 1, 1.5 and 2 px. The kit as signed off writes the lengths below in pixels, of space (`padding`, `margin`, `gap`) and of line (a border's width, a stroke), rather than by a design token: each is off the scale, or on it and written raw. A position and a size are no space and no line of the design rule, and are not listed.

- `.k-mark .s`: `stroke-width: 2`, on the scale, and written raw.
- `.k-mark .t`: `stroke-width: 1.6`, off the scale.
- `.k-mark .f`: `stroke-width: 2`, on the scale, and written raw.
- `.k-mark .c`: `stroke-width: 2`, on the scale, and written raw.
- `.k-mark .d`: `stroke-width: 1.8`, off the scale.
- `.k-mark .b`: `stroke-width: 2.4`, off the scale.
- `.k-button`: `padding: 0 18px`, off the scale.
- `.k-input`: `padding: 0 10px`, off the scale.
- `.k-input--multi`: `padding: var(--space-8) 10px`, off the scale.
- `.k-readout-plate`: `padding: var(--space-4) 10px`, off the scale.
- `.k-table--wrap td, .k-table--wrap th[scope='row']`: `padding-top: 4px`, on the scale, and written raw.
- `.k-table--wrap td, .k-table--wrap th[scope='row']`: `padding-bottom: 4px`, on the scale, and written raw.
- `.k-dial .ring`: `stroke-width: 2`, on the scale, and written raw.
- `.k-dial .tick`: `stroke-width: 1.5`, on the scale, and written raw.
- `.k-dial .hand`: `stroke-width: 3`, off the scale.
- `.k-keep`: `padding: 0 10px`, off the scale.
- `.k-keep-pause`: `border-left: 3px solid currentColor`, off the scale.
- `.k-keep-pause`: `border-right: 3px solid currentColor`, off the scale.
- `.k-json`: `padding: var(--space-8) 10px`, off the scale.
- `.k-kbd`: `padding: 0 6px`, off the scale.

## The additions' departures

- `.k-meter--person .k-meter-value`: an amber fill edged in 1 px (`line-hair`), where DS-COLOUR-005 asks 2 px. The mark is 4 px wide, and two edges of 2 px would leave no amber between them.
- `.k-item--leads`: its left edge is `item-person-edge`, near black in both themes, where DS-SHAPE-001 says amber. The part is set aside for the first release, and no board draws it.
- `[data-size='phone'] .k-row`: 6 px of padding above and below (`calc(var(--space-4) * 1.5)`), where DS-SHAPE-001 asks a step of 4, 8, 12 or more. A phone's row is 64 px high, and 8 px above and below would take a row of two lines past it. The 6 px is what a row that grew by a line keeps above its first line and below its last.
- `.k-columns` and `.k-column`: a box that scrolls sideways (`overflow-x: auto`), each column fixed at `column-width`, 288 px at a desk, where DS-LIST-001 asks that the columns share the board's width and that a board scroll with the page, "never in a box of its own". Every board that draws a desk's columns undoes both by inline styles.
- `.k-tile`: fixed at `tile-width`, 272 px at a desk, where DS-AGENT-001 asks that on a board a tile be as wide as its column. The boards widen a desk's tile by an inline style.
- `.k-tile-live-part`: two lines of state, the wait with its amber diamond, then the turn's lamp and its live line, where DS-AGENT-001 asks one line of state, and DS-STATE-003 the diamond "and not the lamp", then the agent's note. No board draws it.
- `.k-group-fold`: a square edged in 1 px (`line-hair`), where DS-TRACK-005 asks that the chevron of a line of what closed be "a plain mark with no border". Board 17 takes the edge off by an inline style.
- `.k-outcome-what`: on a phone a close's key and title wrap, where DS-TRACK-005 asks that they be "one line, cut". Board 17 cuts them by an inline style.
- `.k-row > *`: at a desk every cell but the clock's is cut at its end, the title's and the key's among them, the key's column 64 px wide (`space-64`), which a key of 8 characters passes. DS-TYPE-003 asks that no key be cut, and DS-LIST-002 lets a desk's row cut its state alone.
- `.k-row-second > [data-cut]`: a phone row's state cut at one line, where DS-LIST-002 asks that it wrap and is "never cut". The sheet's comments say both, and no board draws the cut.
- `.k-event > *`: at a desk an event's words are cut at the end of their line, where DS-TYPE-003, by its letter, lets no command be cut. On a phone they wrap, a thought's too, where DS-TRACE-001 asks that a thought be cut at its line; boards 12a and 13 cut it by an inline style.
- `.k-two`, `[data-facts]`, `.k-row > *` and `.k-event > *`: `overflow: hidden` round what takes the focus, so the focus ring is cut off at the box's edge, where DS-KEYS-001 asks a ring 3 px wide, 2 px outside the control. `[data-facts]` clips to hide the separator that would open a line.
- `.k-terminal`, and `.k-force` among the parts set aside below: a dark plate with no focus ring of its own. In the light theme `ring` is the plate's own colour, `#111111`, so the ring of a press on the plate cannot be seen, where DS-KEYS-001 asks the ring in both themes, for 3 : 1 against every surface that it meets. In dark the two are apart. Board 12a draws a terminal's press (`.k-terminal-more`), board 11 a link in `.k-force`, and board 16 a button there.
- `.k-link`: at a desk it has no least size, so a link that stands alone in 14 px text is 18 px high, where DS-SHAPE-003, by its letter, asks 24 by 24 px of every control. On a phone a link in a paragraph has none either (`p .k-link`), so that it keeps its sentence's line; one that stands alone there is not the 44 by 44 px that DS-KIT-008 asks.
- `.k-terminal`: corners of 3 px (`radius-control`), where DS-SHAPE-001 gives a plate 2 px, and DS-TRACE-003 puts a terminal block "on a plate". It departs by the letter of the two.
- `.k-comment--summary`: a fill of `surface`, an edge of 2 px (`line-regular`) and padding, where DS-COMMENT-002 asks that a planner's summary stand "on no panel". No board draws it.
- `.k-preview-list` and `.k-preview-working`: in an act's preview, a list of what it would close, and a piece of that list whose turn runs, where DS-KIT-006, by its letter, asks one sentence, a box for a reason where one is taken, the act and Cancel. No board draws either.
- `[data-size='phone'] .k-sheet`: 390 px wide at most (`sheet-width`), where DS-OVER-001 asks that search's sheet fill a phone. On a wider phone it stops short of the screen's edge.

Board 19 sets the parts below aside for the first release, as it does `.k-item--leads`. Their classes stay in the sheet, each in a form that its design rule leaves out, and no board draws one but `.k-force`.

- `.k-lanes`, `.k-lane` and the parts named after them: a lane for each plan, and an empty column as a strip, 80 px wide at the least (`strip-width`), where DS-LIST-001 says "The board has no lanes" and asks that no column be narrower than a tile's least width.
- `.k-pager`: a phone's one column between two arrows, where DS-LIST-001 asks one line of four presses above it.
- `.k-board-closed`: a quiet line that counts the done and the dropped, where DS-LIST-001 asks one quiet link that counts what landed.
- `.k-group-head` and `.k-group-row`: a group's head that stays in view (`position: sticky`) and holds a fold, and a sub-group's head (`.k-group-head--sub`), where DS-LIST-002 says that a head "neither folds nor stays in view" and that a table has no sub-group.
- `.k-force`: a banner on a dark fill (`banner-fill`), where DS-ATTN-002 asks a quiet line under the bar. Boards 11 and 16 draw it.
- `.k-event-foot` and `.k-event-sep`: a foot under a step opened in place, where DS-TRACE-001 asks that detail open "with no foot".
- `.k-boundary`: a line across the trace, 1 px at a turn and 2 px at a session (`.k-boundary--session`), where DS-TRACE-002 asks "no line where a turn or a session begins or ends".
- `.k-checklist`: a box edged in 2 px (`line-regular`) that stays in view (`position: sticky`), where DS-TRACE-005 asks that the checklist stand folded under the piece's head.
- `.k-outcomes-head`: a caption over the list of what closed, where DS-TRACK-005 says that the list has none.
- `.k-outcome-taught`: a second line under a close, what the piece taught, where DS-TRACK-005, by its letter, asks that a piece's close be one line.

## Board 16's earlier forms

Board 16 draws two conditions as their rules had them before their present text: out of reach as a hatched square before its line, with its sentence and Read now on a band; and a page still reading as rows of empty cells under the word. DS-COND-001 and DS-COND-003 now ask the quiet line with Try again, and the one word alone. Board 21 draws both as the rules have them: build from board 21.
