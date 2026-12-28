---
covers:
  - ui/design-system/components/additions.css
---

# Columns, a table's groups, and the stations

Holds how a project's pieces are drawn in columns and in a grouped table, and how the stations are drawn. An addition of this product's, by kinegraph's rule for additions; drawn on the boards `02-columns`, `03-group-head` and `06-stations`.

### DS-LIST-001 A column says its name and its count

A board's column has a head: its name, engraved, and its count; at zero, its name alone. A project's board has four columns, in this order, which share its width, each never narrower than a tile's least width (DS-AGENT-001): Waiting (intake, waiting to start), Working, Needs a person (waiting for a yes, needs a person, awaiting sign-off) and Landing. Done and dropped are never columns of a board, since what closed holds them (DS-TRACK-005): one quiet link at the end of the line that opens the board counts what landed and opens Delivered ("18 landed"); beside Board and Table stands the one filter, by plan. A column draws its first five pieces, then "and N more" as quiet link text. The board has no lanes: where it holds more than one plan's pieces, each tile's foot says its plan. A board longer than its screen scrolls with the page, never in a box of its own. A plan is never a tile among its own pieces. On a phone one column shows at a time, with no head: above it one line of four presses, each a column's name and its count, the one shown in weight. Board and Table are a control of two (DS-KIT-011).
**Why:** where work waits, and for how long, is the first thing a column must say (the principle of flow).
**Held by:** a reader.

### DS-LIST-002 A group's head says its plan and its count

A project's table is grouped by plan, the pieces outside any plan last: a group's head is its plan's title in bold, a link (the pieces outside any plan, its words alone), and its count, quiet. It neither folds nor stays in view, and a table has no sub-group. On a phone each row is two lines, a regular row high, and a line more for each that its state wraps to: its key and title, with its age at the line's end, then its state, whole: it wraps and is never cut. The two lines stand together, at the row's middle: the same space above the first as below the second, and less between them than either, so that a row's state is read with its own title and never with the next row's. A row never cuts what it must show: its age is never cut and never wraps, and the title before it gives way. What a row may cut, a desk row's state and a phone row's title, it cuts at one line as a tile cuts its live line: the cut declared (`data-cut`), its whole text in its title (DS-AGENT-001).
**Why:** a grouped list is read by its heads; a head that scrolls away loses what its rows are. A clock cut to an ellipsis says nothing of how long a piece has waited. Figures that break wherever a line ends set one row's money alone and the next one's beside its work, so a column of rows cannot be read down.
**Held by:** on the canvas, the render (`render.ts`): on a phone a grouped table's figures stand two to a line, the first two then the rest, and a piece's row is two lines a regular row high, its clock and checklist whole at the second's end, its lines nearer each other than its rules, with plants that show each caught; the rest, a reader.

### DS-LIST-003 The stations stand in order, the slowest marked

The nine stations stand in their order: plan, intake, queue, investigate, build, verify, land, deploy, judge. Each has its count, the age of its oldest piece, and a mark of its own, distinct from every state's mark. Its two facts are two lines at every width: "oldest 22 h 20 min", whole, on one (`k-station-oldest`), and, where its oldest has waited past its usual wait, "past its usual 3 h" on the next (`k-station-past`); on a phone the stations stand two to a row, as many as keep the first on its line. The station plan counts the plans whose revision waits for acceptance or is being planned, as Overview does; a plan whose accepted revision is worked stands at no station, its pieces do. The slowest is the station whose oldest piece has waited longest, worked out from the figures and never given; it has a 4 px edge and says slowest; no colour marks it. While the organisation is paused no station is marked slowest.
**Why:** the constraint is the station with the longest wait, and it is seen without a query.
**Held by:** the test "the committed boards hold the rules that a reader held" in `ui/tools/tests/canvas.test.ts`: on every board the station marked slowest has the largest oldest age of its row, and each station's mark differs from every other's; the screenshot test `marks-distinct-without-colour` in the product.

### DS-LIST-004 A list's figures stand in columns

In the rows of one list each figure stands in the same column, whatever the row holds: a row's clock has a column of one width in every row (`k-row-clock`, `clock-width`), and figures are set in the mono face in tabular numerals, as every value is (DS-TYPE-002), so that ages, counts and amounts line up from row to row; a grouped table's figures too, at both sizes (`k-table--groups`, each figure's cell in `k-mono-s`). A column of figures stands right, and so does its head (`.k-table th.k-num`), over its figures.
**Why:** a list is read down its columns; a figure that moves with its neighbour's words cannot be compared.
**Held by:** a reader.
