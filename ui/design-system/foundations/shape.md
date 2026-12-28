---
covers:
  - ui/design-system/foundations/tokens.json
---

# Space, shape and density

Holds the space scale, the radii, the lines, the one raise, the two densities, the least target and a phone's sizes. Origin: kinegraph's leaf of the same name at bf926c90, adapted (`ORIGIN.md`).

### DS-SHAPE-001 Space, radius and line from the scale

Space comes from an 8 px unit, in steps of 4, 8, 12, 16, 24, 32, 48 and 64. Radius is 3 px on controls, tabs, tiles, modules and a terminal block, 6 px on panels, 2 px on the smallest plates: a readout's, an agent's mark, a sheet's grip, a small tag. Lines are 1, 1.5 and 2 px. The 4 px edge has five uses and no other: a selected row or entry, in ink at its left; the slowest station, at its foot; a value out of its range; an item that leads, in amber at its left; and a session's mark on the scrubber. What is off in a trace has its own marks, and a line added to a difference its plus, each with no 4 px edge.
**Why:** few values, so a page lines up.
**Held by:** a reader, until the lint `space-scale`, over the screens' own lengths; the kit's lengths that depart from the scale as signed off stand in `ui/design-system/canvases/departures.md`; the additions write every length by a design token, which the test "an addition reads design tokens alone" in `ui/tools/tests/additions.test.ts` holds.

### DS-SHAPE-002 Only buttons stand proud

A button stands 3 px proud and sinks on press. Nothing else casts a shadow.
**Why:** depth says "this can be pressed", and nothing else.
**Held by:** the lint `shadow-on-buttons-only`, over every sheet: no `box-shadow` or `text-shadow` but `none`, `initial` or one whose every shadow opens with `inset`, and no `drop-shadow()`, in a rule of which a selector does not hold the word `button`; the rest, and how far a button stands, a reader.

### DS-SHAPE-003 Two densities, and the least target

Regular: 36 px rows and 14 px text, for pieces, plans and forms. Dense: 24 px rows and 12 px mono, for turns, lines of the log, checks and attempts. Every control, and every row that is pressed, is at least 24 by 24 px on a desk. A link in words is as high as its text there, where a circle of 24 px round it meets no other target (WCAG 2.5.8); so is a line that nobody presses (an entry of a checklist, a line of a terminal or of a difference). A phone's sizes are DS-SHAPE-004's.
**Why:** hundreds of items read at a glance; WCAG 2.5.8 for the targets.
**Held by:** a reader, until the accessibility test `target-size`, over every page of the handbook.

### DS-SHAPE-004 A phone's sizes are a second value of the size tokens

A size token may carry a second value, `phone`, which holds wherever a part stands in `[data-size='phone']`: on a phone a target, a control and a dense row are 44 px, a field is 48 px high and its text 16 px, a field of several lines (`k-input--multi`) as tall as its rows with its text 16 px, a regular row 64 px, for two lines. Every other value is the desk's. One markup draws both.
**Why:** a thumb needs 44 px (WCAG 2.5.5), and a phone's browser zooms into a field under 16 px; one markup keeps the two sizes one system.
**Held by:** the test "a size's phone value is written under the phone's scope" in `ui/tools/tests/additions.test.ts`; that a phone board's targets and fields meet it, the render check `phone-targets` of `ui/tools/render.ts`, a reader until it runs in a test.
