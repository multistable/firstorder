---
covers:
  - ui/design-system/components/kit.css
---

# Empty, error and out of reach

Holds what a page shows while it reads, when it holds nothing, when it cannot reach the server, and how its lists keep up. Origin: kinegraph's leaf of the same name at bf926c90, adapted (`ORIGIN.md`).

### DS-COND-001 Out of reach keeps what it has

When a read fails, the page keeps what it holds and says so in a quiet line under the bar ("Offline · showing 10:02"), with Try again. What it last read is hatched, each on its own box (`k-out`): an ask's wait and its answers, which cannot be sent, so that it is never taken for paused nor for an act that is off (its reason beside it). It is for a read that failed and will be tried again; a transcript that cannot be shown from here is DS-COND-005's.
**Why:** a team reads the last known state rather than a blank, and knows it cannot be reached rather than that someone paused it.
**Held by:** a reader, until the end-to-end test `out-of-reach-keeps-what-it-has`.

### DS-COND-002 Empty says what would fill it

An empty place says what would fill it, and offers the one act that does, where the role holds it.
**Why:** an empty place is the first thing a new team sees.
**Held by:** a reader.

### DS-COND-003 Reading is one word

While a page is read for the first time it shows its bar and, under it, the one quiet word Reading, without shimmer: the page's body is that word alone.
**Why:** DS-MOTION-001; and no layout jumps when the answer comes.
**Held by:** a reader, until the unit test `reading-shows-its-frame`.

### DS-COND-004 Every list keeps up, and each can be paused

Every list and page follows the organisation's feed, resumed by the number of the last line that it holds, and each carries kinegraph's keep control: keeping up, or paused at line 142. A paused list says so, holds still, clocks included, and offers Keep up, which catches up from the line where it stopped. On a piece's trace the follow control is the keep control (DS-TRACE-006): a page never carries both.
**Why:** a factory that runs itself is watched as it runs; a list read on request would show work that has moved. The pause is the way to read a list that moves (DS-MOTION-002).
**Held by:** a reader, until the unit test `lists-keep-up`.

### DS-COND-005 A transcript that cannot be shown from here says where it is kept

Where the lake's gateway listens inside the organisation's network and the browser is outside it, a transcript's place says where the transcript is kept, why it cannot be shown from here, and the command that reads it from inside, in a block of mono text (DS-KIT-009), on the kit's empty part. It is not hatched and offers no Read now: trying again changes nothing. Everything that the control plane holds of the piece still shows.
**Why:** a gateway that is private by the organisation's choice is not a failure, and a retry that can never succeed teaches a team to ignore out of reach.
**Held by:** a reader. Drawn on the board `16-objects-and-reach`.
