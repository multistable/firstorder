The app's web pages, built into a bundle that the program embeds and serves.

`src/shell/` holds what every page shares, the table of addresses first; each page stands in a folder of its own under `src/pages/`. [`../AGENTS.md`](../AGENTS.md) states the workspace's rules and words, which join these.

## Rules

- **A built page draws what its signed boards draw:** their words in their order, their parts, where each stands, its colours, then the picture itself, at each width that a board was signed at. In dark it is held so to a board that was signed in dark, and where none was, to the light one's words, its parts and where each stands, and to no picture. Held by `pnpm --dir ui run screens`, for each state that a page's `states.tsx` names; one that names none fails the run. That a page names every state that was signed is held by review.
- **A board that cannot be built as it is drawn goes back to the maintainer with both pictures,** and neither the board nor the page is bent to pass. Held by review.
- **A page's markup departs from its board's only as the list in [`departures.ts`](../tools/src/screens/departures.ts) says,** each departure with the rule that asks for it, and shown to the maintainer before it is added. Held by the same command, which reads of a part its element, its `k-` classes and its `role`, `type`, `title`, `placeholder`, `disabled`, `href`, `data-cut` and `aria-` attributes. A reader holds the rest: any other attribute, an `aria-` attribute that names another element by its id, as `aria-labelledby`, and an element that only lays out or sets words, as `<b>` in place of `<span>`.
- **A page is built in its own folder, and writes in no other page's:** its `page.ts` says how it is drawn, and its `states.tsx` in which states it is held to a board. The table names every page already, so that building one leaves the table as it is. Held by review.
- **A colour is read from a design token, never written raw,** in a stylesheet, a `style`, a `<style>`, an attribute or `index.html`, so that dark follows by itself. Held by the same command, but for a system colour, as `CanvasText`, and a stylesheet that the app takes from a package outside `src/`: `tests/layout.test.ts` holds the kit's to what the boards say, and a reader any other.
- **The app imports another package by its name, never by a path that leaves `ui/app/`.** It has no `rootDir`, since the kit and the TypeScript client publish their sources, which `rootDir` would refuse. Held by oxlint's `no-restricted-imports`, shown by the planted faults of `tools/xtask/planted/ui/app/`. A reader holds what it does not see: an import made while the app runs, `import(…)`, and a path that goes into a folder of the app and climbs back out of it.
- **No link of a page leads to a page that is not built, and a page is not built while its adapter lacks a fact or an act that it cannot stand without,** so that no reader stands before a blank or a made-up value. Held by the compiler: `addressOf` of [`link.ts`](src/shell/link.ts) takes the pattern of a built page alone, and no adapter is called without what the `lacking.ts` beside it names, as the examples of `tests/link.test.ts` show. Whether a page stands without what its `lacking.ts` names is held by review: sign-in is built with nothing for either field of its own. The bar leads to its three addresses from every page. That a page's link is written by `addressOf` is held by review.
- **A state's invented data never enters the bundle:** `index.html` starts the pages, `states.html` the states, and only the first is built into it. Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->

- `src/shell/addresses.ts`: the table of addresses. `src/shell/page.ts`: what a page gives it. `src/shell/layout.css`: the layout that the pages share, after the design system's sheet: the kit's, which it imports, then what the signed boards styled for themselves round the kit's parts. `src/shell/window.css`: the one rule that the app's document has and the check's has not, the height of a page's ground. The rest of `src/shell/` is what a page is made with: the frame and its port, how it fits its window, how it takes an act, how it sends a command, how it says an instant and how it tells a list's lines apart.
- `src/pages/piece/`: the page to copy, by [`a-page-and-its-port.md`](../../.agents/patterns/a-page-and-its-port.md): how a page, its port, its states and its adapter are written, and how the check is pointed at them.
- `src/pages/overview/`: what waits for the reader over every project, and how many pieces of each stand where. Its adapter reads the asks and the server's counts, and its [`lacking.ts`](src/pages/overview/adapter/lacking.ts) says what no endpoint answers.
- `src/pages/sign-in/`: where whoever is not signed in begins. It has no bar, and stands on the kit's `Ground`. How it stands is read from its address, once: the organisation's id is in the query, as `org`, and an invitation's link holds its code after `#`, `/sign-in?org=<id>#<code>`, which a browser sends to nobody. The page takes the code out of the address before anything else, holds it in memory alone, and sends it in the body of one call. Its [`lacking.ts`](src/pages/sign-in/adapter/lacking.ts) says what the server does not answer yet.
- `src/states/`: the start of `states.html`, which draws one state of one page, for the check alone.
- `tests/`: what needs no browser. `browser/`: the built bundle in the pinned browser, which `screens` runs and `verify` does not; and the pages as the built program serves them, which CI alone runs.

## Language

Owns:

- **app**: `ui/app/`, the web pages and what they share. Never the program, nor a part of it.
- **page (of the app)**: what stands at one address of the table, whether it is built yet or not.
- **address (of a page)**: a pattern of the table, as `/pieces/:piece`, whose words after `:` name what it holds.
- **state (of a page)**: a page with the data that one of its signed boards draws, named as `piece/question`. Another sense than the kit's state, and than a piece's.
- **port (of a page)**: the type that says what a page draws and what it may do, in the page's own `port.ts`. Another sense than a context's port, which its `infrastructure` implements, and than a port that a program listens on.
- **act (of a page)**: one of the calls that a page's port has, which ends as done or as the server's refusal.
- **adapter (of a page)**: what gives a page's port by the TypeScript client's calls. Another sense than a context's.
- **sender (of a page)**: what sends a page's commands, one for as long as the page lives: it makes the key of each, and keeps the key of one that may have been written though no answer says so. Another sense than board's, who sends a command to it, and than a delivery's.
- **signed board**: a board of `ui/design-system/canvases/screens/`, which the maintainer signed off as a screen. Its record is `sign-off.md` beside it.
- **departure (from a board)**: markup that a page draws otherwise than its board, since a rule asks for it, and that is drawn alike.
- **bundle**: `ui/bundle/files/`, the built app, which git does not hold.
- **Needs you**: what waits on the reader. This word and those after it are said at a screen, and no page of the specification states them yet, but for _way in_.
- **in force**: said of what holds for everyone on every page, the organisation's pause or a server out of reach: a quiet line under the bar.
- **Outside any plan**: the pieces of no plan.
- **Board, Table**: the two sides of a project's control of two.
- **Delivered**: the view of what closed, a line for each close and each revert: landed, answered, dropped, reverted. "What closed" is the part's name in the design system alone.
- **reverts … its landing of …, by …**: what a revert's line says of the landing that it undid.
- **trace (of a piece)**: its one timeline of events, over every session and turn. Another sense than a request's, which `crates/AGENTS.md` states.
- **at work**: said of an agent, and of its piece, from when a pool took a turn of it until that turn ends or is lost for good.
- **lamp**: the mark of an agent at work, half lit, blue and steady. It says one thing: that the agent's turn host reported less than two minutes ago, by the server's clock. It is judged as the page is drawn, and an open page keeps it until the piece is read again; one that is out is not drawn. The kit draws it, in its area `live`: another sense than a trace's Live.
- **what the agent does now**: the words that its turn host last reported, or the newest note of its turn where that came later or holds them whole; never a note from a laptop, or of an earlier turn. It is said once among what happened, only while the lamp is lit, and under the title too, but where the turn is stopping. A note, board's word, stays; words that no note says are gone with the turn.
- **checklist**: the steps that an agent keeps of its work, said as so many of all done.
- **Live, Back to live**: a trace kept at its end, and the press that goes back to it.
- **calls, files changed so far**: what stands under an agent's note, and what stands at the head of a trace.
- **reached, not yet reached**: said of a comment and its agent.
- **The planner**: who writes a planner's summary, a comment on how its plan stands.
- **held for, Pass on, Edit, then pass on**: an agent's words held for a member, and the presses that pass them on, as written or changed.
- **Send**: the press of a comment.
- **Nothing found**: what search says where it finds nothing.
- **keeping up, paused at line N**: a list that follows the organisation's feed, and one that the reader paused.
- **out of reach, Offline**: what was read before and cannot be read now, and the word that a page says of it.
- **Reading**: a page that is not read yet.
- **managed by**: who manages what a lock holds.
- **way in**: how a piece came in: board's **channel**.
- **broken**: a place of the organisation's set-up that is broken; disabled, suspended and repair are said of the places themselves.

Reads from [`../AGENTS.md`](../AGENTS.md): design token, kit, part, canvas, sheet, width; from [`typescript/AGENTS.md`](../../typescript/AGENTS.md): TypeScript client; from [`board.md`](../../docs/spec/board.md): channel, note; from [`flow.md`](../../docs/spec/flow.md): turn, claimed, stopping, turn host, report, pool.

Never says: lane; ledger; client, alone.

## Commands

```sh
pnpm --dir ui run screens  # builds the app, and holds each page to its boards
pnpm --dir ui/app run test  # the tests that need no browser
```
