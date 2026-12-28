# firstorder's design system: kinegraph's, adapted, and its additions

kinegraph's design system and its tools, copied whole at `bf926c90` (Apache-2.0, The kinegraph Authors; the faces under OFL-1.1), held to firstorder's screens where the two clash, with this product's additions drawn as kit parts. Where each file comes from, and what differs: [`ORIGIN.md`](ORIGIN.md). The system itself: [`design-system/README.md`](design-system/README.md). How to work in the workspace: [`AGENTS.md`](AGENTS.md).

## Run it

`cargo xtask verify --member ui` runs every check of the workspace with the pinned Node, pnpm and ast-grep: the install from the lock, the layout, the rules of ast-grep, oxlint, the types of each package, the generated files (`generate.ts --check`), the canvas (`draw.ts --check`), its boards (`boards.ts`), and the tests of `ui/tools/`, which hold the three as well. With `--fast` it runs all but the tests. `pnpm --dir ui run gen` writes the generated files, `pnpm --dir ui run draw` the canvas, and `pnpm --dir ui run boards` checks every board of a canvas.

The leaves name the render, `ui/tools/render.ts`, which `pnpm --dir ui run render` runs in the browser that `cargo xtask doctor --install` installs. It measures each board of the canvas `additions`, writes its height in `ui/tools/src/draw/heights.json`, from which `draw` takes it, and finds what a reader would: a part past its frame's right edge, a text cut that the kit does not declare cut, mono text that joins letters, an id or a figure broken across two lines, a phone's targets and fields. In each run it plants a fault of every kind that it looks for, and one that it does not find fails the run. Four classes, `k-lanes-head--empty`, `k-table--groups`, `k-event-foot` and `k-event-sep`, are drawn by no board today, so the checks of those parts rest on their plants alone, and a green run is no picture of them. With `--check` it writes no height, and names each that is stale: the job `render` of the workflow `ci` runs that. No check of the member starts a browser. The pictures of the boards are left in `target/render/`.

## Left behind, and why

- **The graph.** firstorder draws no graph of modules: the leaf `patterns/graph.md` and its 9 rules (DS-GRAPH-001 to 009), the graph's 10 colours and `node-min-height`, the kit's graph parts (node, its ports and the graph's lines), and the one departure, `k-node--pending`.
- **kinegraph's canvases** `system`, `run` and `runs`, with their sign-off records: they draw kinegraph's runs and graph; the canvas `additions` is this system's, and the tests that pinned the signed canvas now pin it.
- **The page and the handbook**: kinegraph's `app`, its kit in React but the two files of its states' marks, and the script `handbook`.

## The rules: 46 of kinegraph's, 84 here

Of kinegraph's 46, 9 are left behind with the graph and 37 kept. The canvas's `10-rules` draws the first two tiers before and after.

- **Rewritten (5)**: DS-STATE-002 (a piece's role and what it waits on, paused and quarantined beside), DS-KIT-004 (a piece's and a plan's head figures), DS-WORDS-001 (the program's words: project, plan and piece; revision, never version), DS-COND-004 (every list keeps up, with kinegraph's pause), DS-TYPE-005 (the organisation's zone, said once; the clock).
- **Changed (10)**: by a clash, DS-KIT-001 (the guard is for Stop and the organisation's pause) and DS-KEYS-002 (one key for each answer that can be undone, decline among them); DS-BOARD-004, widened to the parts of `additions.css`; DS-MOTION-002 (every list keeps up with the organisation's feed, where kinegraph's run page kept up with its record), DS-KIT-003 (a refusal's fields are the program's, and a conflict is not drawn as a failure), DS-SHAPE-001 (where the 4 px edge stands, where kinegraph's closed a node), DS-COLOUR-001 (amber fills the answer that the recommendation names, Decline included, where kinegraph's filled Approve and Run again), DS-COND-001 (out of reach is a quiet line under the bar, and what was last read is hatched; a transcript that cannot be shown from here is DS-COND-005's), DS-COND-003 (reading is one word) and DS-STATE-001 (a tile and a row carry a mark only where a person is needed or an agent is at work, where kinegraph's put the word beside the mark on every node, chip and row).
- **New by a clash (2)**: DS-KIT-006 (a destructive act previews, then confirms, and has no key) and DS-STATE-003 (amber marks and never moves).
- **Re-worded, the substance unchanged (10)**: DS-COLOUR-002, 004; DS-TYPE-001, 003; DS-SHAPE-003; DS-KIT-002; DS-BOARD-001, 003, 005, 006. DS-COLOUR-002 is wider than kinegraph's "failure red": red is what failed a piece, or a place of the organisation's set-up that is broken, each red mark with its word, and never "needs a person".
- **Stand as written (12)**: DS-COLOUR-003, 005, 006; DS-TYPE-002, 004; DS-SHAPE-002; DS-MOTION-001, 003; DS-KIT-005; DS-COND-002; DS-KEYS-001; DS-BOARD-002.
- **Added with the additions (45)**: DS-SHAPE-004 (phone sizes); DS-KIT-007 (sending, then confirmed), 008 (a link), 009 (mono text that wraps, a command's flag held with its value), 010 (a lock) and 011 (a control of two); DS-AGENT-001 to 004 (a tile, an agent at work, who works a piece); DS-LIST-001 to 004 (a project's columns, a table's groups, the stations, figures in columns); DS-ATTN-001 to 003 (an ask, the levels of attention, a flood); DS-RANGE-001 to 003 (ranges, meters and trends); DS-TRACK-001 to 005 (a piece's pull requests, and what closed); DS-TRACE-001 to 008 (the trace); DS-COMMENT-001 to 003 (a comment, a planner's summary, an agent's held words); DS-OVER-001 to 004 (search's sheet, an entry, a preview, a small menu); DS-PLAN-001 to 003 (a plan's pieces, its milestones, a revision's ask); DS-COND-005 (a transcript that cannot be shown from here); DS-BOARD-007 (a drawing is 8000 px at most on a side).

## The clashes, decided

Amber is any wait for a person and the answer that moves it on (DS-COLOUR-001); blue is a turn that runs now and nothing else, red what failed a piece or a broken place of the set-up, and amber marks a piece and never moves it (DS-STATE-002, 003); nothing blinks, a running turn is a steady lamp (DS-MOTION-001, DS-AGENT-002); every list keeps up, each with kinegraph's pause (DS-COND-004); the guard is for Stop and the organisation's pause, any other destructive act previews then confirms (DS-KIT-001, 006); one key for each answer that can be undone (DS-KEYS-002); the organisation's zone, said once (DS-TYPE-005); B612 for sentences, buttons in capitals (DS-TYPE-002, the kit's buttons).

## The additions

Each a set of `k-` parts in `ui/design-system/components/additions.css`, from tokens alone (the test "an addition reads design tokens alone"), named on the post-its "Addition to the system" of the drawings that use it.

- A piece: its tile with an agent at work (`k-tile`, `k-who`), its row (`k-row`), and its age in a column of one width (`k-row-clock`).
- A project: its columns (`k-columns`, `k-column`), and what closed (`k-outcomes`, `k-outcome`).
- What waits on a person: an ask (`k-items`, `k-item`), and an answer that takes a value (`k-ask-value`); a destructive act previewed (`k-preview`).
- A stream: the trace (`k-trace`, `k-event`, `k-terminal`, `k-diff`, `k-files`, `k-check`), and a comment (`k-comment`, `k-comment-box`).
- Over the page: a layer under its press (`k-floats`, `k-float`), a small menu (`k-chooser`, `k-menu-head`), search's sheet (`k-sheet`, `k-sheet-foot`), and an entry of a list (`k-entries`, `k-entry`).
- The frame's bar, and a run of facts, which breaks between its facts.
- Values: ranges, meters and trends (`k-meter`, `k-measure`, `k-trend`, `k-trend-ends`), and mono text that wraps (`k-code`, `k-code-flag`).
- A link (`k-link`), a lock (`k-lock`), a control of two (`k-two`), and out of reach (`k-out`).
- Phone sizes: the `phone` value of 22 size tokens, under `[data-size='phone']`.

**Set aside.** The canvas's `19-not-in-the-first-release` lists the additions that no screen of the first release draws, such as the stations and a pull request's track of steps. Their classes stay in the sheet, and the functions that draw their parts in `ui/tools/src/draw/`; nothing of the first release is built with them.

The kit's own parts gain the stop's phone sizes, the reading cell's width, a phone's multi-line field and a figures column's head that stands right (`.k-table th.k-num`). Every figure is kept whole, its unit with it ("22 h 20 min"), and a day whole in every month; an id in a sentence is one word, as a figure is (`k-mono`: a piece's key, a pull request's number, a handle, a repository's name), and each id of a mono text has its own `k-mono` (`idsHeld`); a separator holds to the word before it. A text that is cut by design has its whole text in its title, and the cut is declared (`data-cut`).

The canvas draws one project, Orchard, from one list (`ui/tools/src/draw/content.ts`, with its record in `record.ts`): each piece once, open or closed, with its plan and its role; each close and revert once, in its record, with its time, its person and its pull requests; the pieces whose decisions a revision cites. The columns, their counts, the stations and each line of what closed are worked out from it. The test "the committed boards hold the rules that a reader held" refuses a piece that the list does not hold, with no key let off by name; a place that names a piece with another title than the list's; a close told at another time, by another person or of another kind than the record's; and a count of what closed that disagrees with the plans' counts, which are held once.

## The canvas

In `ui/design-system/canvases/additions/`, written by `pnpm --dir ui run draw` from `ui/tools/src/draw/`, but for the signed-off sheet that its boards link; each addition in its states, light and dark, at 1440 and 390.

| Drawing                       | What it draws                                                                                                                                                                                          |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `00-overview`                 | one ask; a project's four columns with one plan's pieces, under its filter and what landed; two meters; a link                                                                                         |
| `01a-tile-states`             | every open state of a tile in its column: a key, a title, one line of state, a foot of its plan's name and its age                                                                                     |
| `01b-tile-ways`               | a tile in its column against its row in a table, its column's word first and its engineer at its end; its age                                                                                          |
| `02-columns`                  | a project's four columns, which share the width, each head its name and its count; what landed a quiet link; one plan's pieces alone; on a phone one line of four presses and one column               |
| `03-group-head`               | a project's Plans section, and its table by plan, each group's head its plan's title and its count                                                                                                     |
| `04-needs-you`                | an ask by the one pattern, on Overview and on its thing's own page; another's answers off; out of reach, hatched; an answer that takes a value; a command to copy; the second step of Close and Remove |
| `05-ranges`                   | in band, below, past, a person's wait past, and two trends                                                                                                                                             |
| `06-stations`                 | the stations' circles beside the states' squares and diamonds; working, paused, quiet; a station's oldest and how far past its usual, two lines; two to a row on a phone                               |
| `07-pull-requests`            | a piece's side: owner and engineer, money, its pull requests and its checks as rows in words, a failed check the bare X; a phone's row of facts and one quiet link                                     |
| `08-sending`                  | before, sending, confirmed, refused                                                                                                                                                                    |
| `09-phone-sizes`              | the desk's sizes and the phone's, from one markup, a field of several lines among them; Stop under its guard, closed and lifted                                                                        |
| `10-rules`                    | the rules rewritten and changed, before and after                                                                                                                                                      |
| `11-links`                    | a link at rest, under the pointer, in focus and where the reader stands; in a sentence and on a banner                                                                                                 |
| `12a-trace`                   | a piece's stream: Activity, its notes, the live one with the working mark; the trace, each note a bold head with its calls under it, a mark only on a failure; a call opened, with no foot             |
| `12b-trace-follow`            | the checklist folded under the piece's head and open with ticks; Live, and N new lines with Back to live                                                                                               |
| `13-comments`                 | a comment reached and not yet reached, and the box; an answered question's line; the planner's summary with what it worked opened; a plan and a piece once closed                                      |
| `14-over-the-page`            | a small menu under its press: the person's, a piece's More, the plan filter; search at rest, open at a desk and on a phone, nothing found                                                              |
| `15-plans`                    | a plan's page: its head, its stream by day, a revision's ask with its changes, the box; the pane, Pieces and Brief, on a phone a sheet                                                                 |
| `16-objects-and-reach`        | mono text that wraps, its flags held with their values, a lock, a track's people and its ask, the stations' marks, out of reach, a transcript elsewhere, a page still reading, a control of two        |
| `17-what-closed`              | what closed, as a project's Delivered draws it: a line a close, no mark and no caption, a landed line saying nothing of how it closed, the whole line the press; none                                  |
| `18-frame`                    | the bar at each place, a press as quiet link text, More, and an empty page                                                                                                                             |
| `19-not-in-the-first-release` | the additions set aside: each part, what it was, and where it was signed                                                                                                                               |
| `20-forms`                    | a short form where its press stood, with Cancel; a field's help line; a value shown once, with Copy                                                                                                    |
| `21-in-force`                 | the quiet lines under the bar: paused, the month spent, out of reach; the one word Reading                                                                                                             |
