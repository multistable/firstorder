# The design system

What firstorder's screens are drawn to: kinegraph's design system at bf926c90, adapted, with this product's additions. One table of design tokens, the leaves, where the design rules are written, the kit and its additions, which the screens and the boards are drawn with, and the canvas of the additions. Origin: kinegraph's file of the same path at bf926c90, rewritten for firstorder (`ORIGIN.md`); the workspace's [`README.md`](../README.md), a level up, lists what was left behind, rewritten, re-worded and added.

## You are changing X: read Y

| You are changing                                                       | Read                                                                                                    |
| ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| a colour, or a pair that must stay legible                             | [`foundations/colour.md`](foundations/colour.md), then [`foundations/tokens.md`](foundations/tokens.md) |
| a face, a size of type, or how a key, a value or an instant is written | [`foundations/type.md`](foundations/type.md)                                                            |
| a space, a radius, a line, a shadow, a density, a target or a phone    | [`foundations/shape.md`](foundations/shape.md)                                                          |
| a duration, or what moves                                              | [`foundations/motion.md`](foundations/motion.md)                                                        |
| a value against its range, a meter or a trend                          | [`foundations/range.md`](foundations/range.md)                                                          |
| a part of the kit, or an addition to it                                | [`components/kit.md`](components/kit.md), then [`components/parts.md`](components/parts.md)             |
| a piece's tile, an agent at work, or who works a piece                 | [`patterns/agent.md`](patterns/agent.md)                                                                |
| a project's columns, a table's groups, or the stations                 | [`patterns/lists.md`](patterns/lists.md)                                                                |
| Needs you, or what is in force for everyone                            | [`patterns/attention.md`](patterns/attention.md)                                                        |
| a piece's pull requests, or what closed                                | [`patterns/track.md`](patterns/track.md)                                                                |
| a piece's trace: its calls, its output or its checklist                | [`patterns/trace.md`](patterns/trace.md)                                                                |
| a comment, a planner's summary, or an agent's held words               | [`patterns/comments.md`](patterns/comments.md)                                                          |
| search's sheet, an entry of a list, an act previewed, or a small menu  | [`patterns/over.md`](patterns/over.md)                                                                  |
| the marks of a plan's pieces and milestones, or a revision's ask       | [`patterns/plan.md`](patterns/plan.md)                                                                  |
| how a piece's state is drawn                                           | [`patterns/state.md`](patterns/state.md)                                                                |
| a place that is empty, being read, out of reach or keeping up          | [`patterns/conditions.md`](patterns/conditions.md)                                                      |
| the focus ring, or an act by keyboard                                  | [`patterns/keys.md`](patterns/keys.md)                                                                  |
| a word that a screen says                                              | [`words/words.md`](words/words.md)                                                                      |
| a canvas, or a board of one                                            | [`canvases/drawing.md`](canvases/drawing.md)                                                            |
| a design rule, or what holds one                                       | [`design-rules.md`](design-rules.md), then its leaf                                                     |

## Folders

- `foundations/`: `tokens.json`, the one source of the design tokens, in the Design System artifact's own shape, a size's phone value among them; `contrast.json`, the pairs whose contrast is held; the leaves of colour, type, shape, motion and ranges; and `tokens.md`, written from the first two.
- `fonts/`: the three open faces, each file as published, with its licence.
- `components/`: `kit.css`, kinegraph's parts; `additions.css`, this product's, which the sheet carries after them; their leaf; and `parts.md`, written from both and `tokens.json`.
- `patterns/`: the leaves of the tile and the agent, the lists, Needs you, the pull requests and what closed, the trace, the comments, what stands over the page, a plan's pieces and milestones, the states, the conditions and the keys.
- `words/`: the leaf of what a screen says.
- `page/`: the page's stylesheet, `firstorder.css`, the canvas's but with the faces by their files of `fonts/`, and `parts.json`, the kit's classes by heading; `pnpm --dir ui run gen` writes both.
- `canvas/kit/`: the canvas's design tokens and stylesheet, which `pnpm --dir ui run gen` writes. `firstorder.css` is written from five sources, `tokens.json`, `components/kit.css`, `components/additions.css`, the faces in `fonts/` and their licences; it is the one stylesheet that a board links, and stands alone.
- `canvases/`: `drawing.md`, the leaf of how a board is drawn; `departures.md`, where kinegraph's kit and the additions depart from the design rules; `canvases/screens/`, the signed screens, the sheet that they were last signed with and their record, `sign-off.md`, none of which a program writes; and `canvases/additions/`, the boards of the additions, which `pnpm --dir ui run draw` writes, and the signed-off sheet that they link, `ds/firstorder/firstorder.css`, which no program writes: whoever changes the sheet copies it there by hand, before it is signed off.
- `design-rules.md`: every design rule by its ID, written from the leaves.
- `sign-off.md`: what the maintainer signed off of the design system, on which day, and what was left open, with the digest of each board, of their sheet and of what each leaf's design rules say.

## How a change is made

1. Change a source: `tokens.json`, `contrast.json`, `kit.css`, `additions.css`, a leaf, or a board's source under `ui/tools/src/draw/`.
2. Run `pnpm --dir ui run gen`, then `pnpm --dir ui run draw`; commit what they write. A board's height is read from `ui/tools/src/draw/heights.json`: where a change of a board's source moves one, `pnpm --dir ui run render` measures it again in a browser and writes it there, and `draw` runs again; where a board grew, that first `render` says that it is cut off at the foot and exits 1, writes the new height all the same, and finds nothing after `draw`. A new board has no height yet: write 8000 for it there, the most that a board may be, and run `draw`, then `render`, which writes the height that it measures, then `draw` again.
3. Where `gen` wrote the sheet again, the boards still link the old one, since no program writes theirs. So, in the same change, copy `canvas/kit/firstorder.css` over `canvases/additions/ds/firstorder/firstorder.css` by hand; then run `pnpm --dir ui run render`, which measures each board again and writes in `heights.json` each height that the new sheet moves; then run `draw` again.
4. Run `cargo xtask verify --member ui`: the generated files, the boards, the tests of the tools, the app and the kit, the types, and the rules of ast-grep. Then run `pnpm --dir ui run render --check`: how the boards are laid out, and their heights.
5. Then `pnpm --dir ui run screens`: where it names a signed screen, the change of the sheet moves that screen, and it is shown to the maintainer, as signed and as drawn now, before it lands.
6. Where a board, the sheet or what a design rule says changed, the maintainer then signs the change off, from the boards as they are now drawn, and only then does it land. [`sign-off.md`](sign-off.md) gains the sign-off, and the line of each file that changed takes its day and the digest that the failing test prints; until its line holds that digest, the test refuses the change, and it refuses a day that opens no sign-off of the list. A test refuses too a generated sheet that was not copied, and the render a height that was not measured after it. A reader holds the rest, and nothing else does: that the maintainer gave the sign-off, that the list says it, and that the line's day is its day.

A leaf opens with a line `---`, then `covers:` and a line `  - <path>` for each path of the code that it covers, or `covers: []`, then a line `---`. Each design rule is `### DS-<AREA>-NNN <title>`, the design rule, a `**Why:**` line and a `**Held by:**` line, which names a test as `the test "<title>" in` and its file, a rule of ast-grep as ``the lint `<word>` ``, or says "a reader"; a test, a lint, a scenario or a check that is to come is named after "a reader, until", and in no other words; every `###` heading of a leaf is a design rule's. A design rule's heading and its `**Held by:**` line hold no `](`. A leaf holds 80 lines.
