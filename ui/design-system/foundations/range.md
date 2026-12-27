---
covers:
  - ui/design-system/components/additions.css
---

# Ranges, meters and trends

Holds how a value is drawn against where it should be, and how a trend is drawn. An addition of this product's, by kinegraph's rule for additions; drawn on the board `05-ranges`.

### DS-RANGE-001 A value is drawn against where it should be

Spend stands against its budget ($880 of $2,500), an age against its target, a plan against its next milestone (11 of 30): a meter, its band the wanted range, edged in `frame`, and the value a mark on it, with its figures beside in mono.
**Why:** normal is quiet, and shown as a range: a drift shows before it is a problem.
**Held by:** a reader.

### DS-RANGE-002 A trend is on the page, with its wanted range

A trend is drawn where its number is, never behind a press: its line in ink, its earlier values muted, its band behind it, and its first and last figures said beneath it (`k-trend-ends`), the first muted at its left, the last in ink at its right, so that it reads without a hover. It opens as its query.
**Why:** a number without its past cannot say whether it is getting better; a figure behind a hover is not read.
**Held by:** a reader.

### DS-RANGE-003 Out of its range, a value stands past the band's edge

A value out of its band is drawn past the band's edge with a 4 px mark and says by how much (6 h, 4 h past). It is ink; it is amber only where it holds work that waits for a person (DS-COLOUR-001).
**Why:** out of range is abnormal, but only a person's wait earns the signal.
**Held by:** the test "the signal fills the kit's parts for a person alone" in `ui/tools/tests/signal.test.ts`, over the additions; the rest, a reader.
