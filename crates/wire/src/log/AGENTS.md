The log as it leaves the program: its entries, and the feed's lines and page.

The module `log/` of the crate `wire/`, whose [hub](../../AGENTS.md) holds its rules.

## Language

Owns:

- **entry**: one line of the log as it leaves the program: its `seq` in the whole log; its spot; `at`; the `actor`; `via`; its event's `kind` and `payload`; the number of the `policy` that judged it; and its `cause`, the `seq` of the line that led to it.
- **spot (of an entry)**: the card a line is about and its revision after it, `card` and `revision`: both, or neither on one about the organisation. `Spot`.
- **payload (of an entry)**: the fields of what happened, which the definition named for its kind states.
- **v (of a stored payload)**: which shape of its kind the store wrote a payload in, from 1; `Event::KINDS` gives it to the store, and no entry carries it.
- **line (of the feed)**: `FeedLine`: an `item`, `FeedItem`: an entry as its reader may see it, and `to`, whom words left out are for, if known; or a page's `end`, `FeedEnd`: `why`, `limit` or `closed`, `FeedWhy`; `after`; and any `people`. `FeedAnswer`: lines, or a refusal.

Reads from others, each in its owner's sense: [the crate's hub](../../AGENTS.md), shape, refusal and via; [`board.md`](../../../../docs/spec/board.md), log, feed, event, card, people (of a page of the feed), revision and policy; and [board's hub](../../../contexts/board/AGENTS.md#language), page (of the feed), whose one shape as a single object is `FeedPage`: its `items` and its `end`.

Never says: lane; ledger.
