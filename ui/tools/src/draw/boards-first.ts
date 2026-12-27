// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The boards of the canvas `additions`
// that draw the first release: each from its parts (`first.ts`) and from Orchard's one list
// (`content.ts`).
import { type Held, PEOPLE, PIECES, piecesOf, type PlanKey, PLANS, OPEN } from "./content.ts";
import {
  type AskNow,
  askNow,
  asksNow,
  answeredNow,
  barLine,
  briefNow,
  closedPieceHeadNow,
  commentBoxNow,
  commentNow,
  dayNow,
  decidedNow,
  paneAskNow,
  paneGroupNow,
  paneLinksNow,
  paneNow,
  planHeadNow,
  planLineNow,
  planLiveNow,
  plansNow,
  revisionAskNow,
  saidOf,
  tableGroupNow,
  confirmNow,
  filterNow,
  floated,
  formNow,
  type Found,
  moreMenu,
  morePress,
  personMenu,
  readingNow,
  searchOpenDesk,
  searchOpenPhone,
  shownOnceNow,
  barNow,
  boardNow,
  callNow,
  closedListNow,
  emptyNow,
  type ColumnNow,
  type Entry,
  followNow,
  foldNow,
  FOUR,
  type Four,
  fourOf,
  headNow,
  noteNow,
  quietLink,
  rowNow,
  sideNow,
  type SideNow,
  sidePhoneNow,
  switchNow,
  thoughtNow,
  tileNow,
  workingNow,
} from "./first.ts";
import {
  type Board,
  esc,
  everywhere,
  grid,
  idsHeld,
  named,
  PHONE,
  postit,
  section,
  zone,
} from "./html.ts";
import { closedCounts, RECORD } from "./record.ts";
import { two } from "./second.ts";

/** The reader of every board: Orchard's engineer AM, so that an ask put to them says "your". */
export const VIEWER = "AM";

/** Returns a piece's plan's name, as its tile's foot says it; none outside any plan. */
export function planName(piece: Held): string {
  return piece.plan === "none" ? "" : PLANS[piece.plan].name;
}

/**
 * Returns Orchard's four columns, each with its open pieces in the order of Orchard's one list; of
 * the plan given alone, where one is given, whose tiles then say no plan, since the board holds one
 * plan's work.
 */
export function columnsOf(plan?: PlanKey): ColumnNow[] {
  const pieces = OPEN.filter((piece) => plan === undefined || piece.plan === plan);
  return (Object.keys(FOUR) as Four[]).map((column) => ({
    column,
    pieces: pieces
      .filter((piece) => fourOf(piece.role) === column)
      .map((piece) => [piece, plan === undefined ? planName(piece) : ""] as const),
  }));
}

/**
 * Returns the line that opens Orchard's pieces: Board or Table; the one filter, by plan, open or
 * shut; and at its right end what landed, as quiet link text that opens Delivered.
 */
export function boardHead(filterOpen = false, phone = false, shown: 0 | 1 = 0): string {
  const { done } = closedCounts();
  // one line at every width: the two, the filter, and at its end what landed, with one gap between them
  return `<div class="row" style="flex-wrap: nowrap; gap: var(--space-12)">${two(["Board", "Table"], shown)}${filterNow([PLANS.signIn.name, PLANS.billing.name], filterOpen, phone)}<div style="margin-left: auto; flex: none; white-space: nowrap">${quietLink(`${done} landed`, "delivered")}</div></div>`;
}

/** Returns a tile in its column, the column's name above it. */
function inItsColumn(caption: string, piece: Held, phone: boolean): string {
  const column = fourOf(piece.role) ?? "working";
  return named(
    caption,
    `<div class="k-column" style="width: auto">${headNow(FOUR[column], 0)}${tileNow(piece, planName(piece), VIEWER, phone)}</div>`,
  );
}

/** The states of a tile on the board, each in its column. */
const TILE_STATES: readonly (readonly [string, Held])[] = [
  ["an agent at work: the lamp, and the agent's newest note in its own words", PIECES.justStarted],
  ["its long note cut at two lines, whole in its title and on its page", PIECES.atWork],
  ["a person is asked while it works: the amber diamond, then its note", PIECES.amberWins],
  ["taken over by a person: no mark", PIECES.person],
  ["paused: the word, no mark", PIECES.paused],
  ["quarantined: the word, no mark", PIECES.quarantined],
  ["working, its wait for a slot not said: no line", PIECES.slot],
  ["out of reach: drawn as any other", PIECES.out],
  ["waiting to start: no line", PIECES.toStart],
  ["intake: no line, outside any plan", PIECES.intake],
  ["your answer: the diamond, in weight", PIECES.question],
  ["another's sign-off: the diamond, in the ink's weight", PIECES.signOff],
  ["a yes: whose word it waits for", PIECES.yes],
  ["landing, a check running: its lamp, and checks running", PIECES.check],
  [
    "landing, a check failed: no line, since its wait is neither a check's nor a merge's",
    PIECES.failedCheck,
  ],
];

/** Board 01a: a piece's tile on the board, in every state, each in its column. */
function tileStatesBoard(): Board {
  const states = everywhere(
    (width) =>
      `${zone()}${grid(
        width,
        4,
        TILE_STATES.map(([caption, piece]) => inItsColumn(caption, piece, width <= PHONE)),
      )}`,
  );
  return {
    file: "01a-tile-states.dc.html",
    title: "01a · A piece's tile: its states",
    heading: "A piece's tile: its states",
    sub: "A key, a title, one line of state, and a foot of its plan's name and its age. A mark only where a person is needed or an agent is at work.",
    body: section(
      "every state of an open piece, each in its column; 1440 and 390, light and dark",
      "DS-AGENT-001, DS-AGENT-002, DS-STATE-002, DS-STATE-003",
      states,
    ),
  };
}

/** Board 01b: a piece's tile on the board and its row in a table, and its clock. */
function tileBoard(): Board {
  const rows = [PIECES.question, PIECES.signOff, PIECES.justStarted, PIECES.check, PIECES.paused]
    .map((piece) => rowNow(piece, VIEWER))
    .join("");
  const ways = everywhere(
    (width) =>
      `${zone()}${grid(width, 3, [inItsColumn("on the board: the words below its column's name", PIECES.check, width <= PHONE), inItsColumn("on the board: whose word it waits for", PIECES.signOff, width <= PHONE)])}${named(
        "in a table's row, where no column says it: its column's word first; its engineer at its end",
        `<ul class="col" style="gap: 0; margin: 0; padding: 0; list-style: none">${rows}</ul>`,
      )}`,
  );
  const clocks = everywhere(
    (width) =>
      `${zone()}${grid(
        width,
        4,
        [
          ["48 s", "under a minute, it moves each second"],
          ["4 min", "after a minute, it moves each minute"],
          ["1 h 12 min", "an hour and more"],
          ["2 d", "a day and more"],
        ].map(([clock, said]) => named(said ?? "", `<span class="k-mono-m">${clock ?? ""}</span>`)),
      )}`,
  );
  return {
    file: "01b-tile-ways.dc.html",
    title: "01b · A piece's tile: on the board, in a row, its age",
    heading: "A piece's tile: on the board and in a row",
    sub: "On the board a tile says the words below its column's name; in a table's row, its column's word first. Its age is said as every duration is.",
    body: [
      section("the tile on the board, and the row", "DS-AGENT-004, DS-LIST-002", ways),
      section("its age", "DS-TYPE-005", clocks),
    ].join(""),
  };
}

/** Board 02: a project's board of four columns. */
function columnsBoard(): Board {
  const drawn = everywhere((width) =>
    [zone(), boardHead(), boardNow(columnsOf(), VIEWER, width <= PHONE, "needs")].join(""),
  );
  const one = everywhere((width) =>
    [zone(), boardNow(columnsOf("billing"), VIEWER, width <= PHONE, "working")].join(""),
  );
  return {
    file: "02-columns.dc.html",
    title: "02 · A project's board",
    heading: "A project's board",
    sub: "Four columns that share the width: Waiting, Working, Needs a person, Landing; each head its name and its count. What landed is no column: a quiet link at the line's right end. On a phone, one line of four presses, then one column.",
    body: [
      section(
        "Orchard's board, every plan's pieces: each tile's foot its plan's name; five tiles a column, then and N more; on a phone the column whose ask is the reader's; 1440 and 390, light and dark",
        "DS-LIST-001, DS-AGENT-001",
        drawn,
      ),
      section(
        `one plan's pieces alone, ${PLANS.billing.name}'s: its tiles say no plan; a column with nothing in it, its name alone; 1440 and 390, light and dark`,
        "DS-LIST-001",
        one,
      ),
      postit(
        "Not drawn",
        "A plan is never a tile among its own pieces, and the board has no lanes. Done and dropped are never columns: Delivered holds them, and the quiet link at the line's end counts them.",
      ),
    ].join(""),
  };
}

/** The calls under the agent's first note: a read, a search, and its thinking. */
const READING: readonly string[] = [
  callNow({ verb: "read", object: "migrations/0041_users.sql", at: "13:02" }),
  callNow({ verb: "searched", object: '"session_id"', at: "13:03" }),
  thoughtNow(
    "a backfill in batches, against one statement that locks the table for the whole night",
    "13:04",
  ),
];

/** The calls under its second note: an edit, a command that failed, and the same command running now. */
const WRITING: readonly string[] = [
  callNow({ verb: "edited", object: "migrations/0042_sessions.sql", lines: "+38 −2", at: "13:51" }),
  callNow({
    verb: "ran",
    object: "make test-sessions",
    ended: "failed",
    took: "48 s",
    at: "13:52",
  }),
  callNow({ verb: "ran", object: "make test-sessions", at: "13:54" }),
];

/** The agent's checklist, three done and one in hand. */
const STEPS: readonly Entry[] = [
  ["done", "Read the tables that hold a session"],
  ["done", "Write the new table's migration"],
  ["done", "Write the backfill in batches"],
  ["doing", "Make the sessions tests pass"],
  ["pending", "Read and write both tables for a release"],
  ["pending", "Drop the old table's writes"],
  ["pending", "Note the release order for the change"],
];

/** A failed command opened in place: its terminal, whose lines scroll inside it, and the difference of its edit; no foot. */
function opened(phone: boolean): string {
  const lines = [
    "test sessions::backfill::keeps_expiry ... FAILED",
    "  left: 2026-12-24T13:51:07Z",
    "  right: null",
    "1 failed, 41 passed; finished in 48.2 s",
  ]
    .map(
      (line) =>
        `<span class="k-terminal-line k-mono-s" style="white-space: pre">${esc(line)}</span>`,
    )
    .join("");
  const terminal = `<div class="k-terminal" style="overflow-x: auto"><div class="k-terminal-head k-mono-s"><span>$ make test-sessions</span><span><b>exit\u00a01</b></span></div><button class="k-button k-button--small k-button--quiet k-terminal-more" type="button">212 lines before</button>${lines}</div>`;
  return `<div class="k-event-open"${phone ? ' style="padding-left: var(--space-8)"' : ""}>${terminal}</div>`;
}

/** Board 12a: a piece's stream, in Activity and on the trace. */
function traceBoard(): Board {
  const activity = everywhere((width) =>
    [
      zone(),
      named(
        "its one line of state while an agent works: its newest note, then how many steps are done, folded",
        workingNow("Writing the backfill", STEPS, false),
      ),
      named(
        "Activity: the agent's notes, the live one with the working mark; the switch, and Live",
        `<div class="col"><div class="row" style="justify-content: space-between">${switchNow(false)}${followNow(0)}</div><div class="k-trace">${noteNow("Reading the migration's tables", "13:02", { trace: false })}${noteNow("Writing the backfill", "13:51", { trace: false, live: true })}</div></div>`,
      ),
    ].join(""),
  );
  const trace = everywhere((width) => {
    const phone = width <= PHONE;
    return [
      zone(),
      named(
        "the trace: each note a head in bold, what the agent did under it in its fold; a mark only on a failure, the bare X; a thought by its first words, dimmed and cut",
        `<div class="col"><div class="row" style="justify-content: space-between">${switchNow(true)}${followNow(0)}</div><div class="k-trace">${noteNow("Reading the migration's tables", "13:02", { trace: true, folds: true, open: true, phone })}${foldNow(READING, phone)}${noteNow("Writing the backfill", "13:51", { trace: true, folds: true, open: true, phone })}${foldNow(WRITING, phone)}</div></div>`,
      ),
      named(
        "a failed command opened in place: its terminal, its lines kept and scrolled inside it; no foot",
        `<div class="k-trace">${callNow({ verb: "ran", object: "make test-sessions", ended: "failed", took: "48 s", at: "13:52" })}${opened(phone)}</div>`,
      ),
    ].join("");
  });
  return {
    file: "12a-trace.dc.html",
    title: "12a · A piece's stream: Activity and the trace",
    heading: "A piece's stream",
    sub: "Activity: the agent's notes, the live one with the working mark. The trace: each note a head, its calls under it, a mark only on a failure. No boundaries, no step's foot, no scrubber.",
    body: [
      section(
        "Activity, and its line of state; 1440 and 390, light and dark",
        "DS-TRACE-001, DS-TRACE-005",
        activity,
      ),
      section(
        "the trace, and a call opened; 1440 and 390, light and dark",
        "DS-TRACE-001, DS-TRACE-002, DS-TRACE-003",
        trace,
      ),
    ].join(""),
  };
}

/** Board 12b: the checklist, open, and the follow line. */
function followBoard(): Board {
  const drawn = everywhere((width) =>
    [
      zone(),
      grid(width, 2, [
        named(
          "the checklist, folded under the head: how many steps are done, and a plain chevron",
          workingNow("Writing the backfill", STEPS, false),
        ),
        named(
          "open: done entries ticked, the one in hand with the working mark, the rest plain",
          workingNow("Writing the backfill", STEPS, true),
        ),
      ]),
      grid(width, 2, [
        named(
          "following, at its tail: Live, a quiet word",
          `<div class="row" style="justify-content: space-between">${switchNow(true)}${followNow(0)}</div>`,
        ),
        named(
          "where the reader opened a line: how many came since, and Back to live, as quiet link text",
          `<div class="row" style="justify-content: space-between">${switchNow(true)}${followNow(14)}</div>`,
        ),
      ]),
    ].join(""),
  );
  return {
    file: "12b-trace-follow.dc.html",
    title: "12b · A piece's stream: its checklist, and following it",
    heading: "A piece's stream: its checklist, following it",
    sub: "The checklist folds under the piece's head, and opens with ticks. On the trace, Live; where the reader opened a line, how many came since and Back to live.",
    body: section(
      "the checklist folded and open, Live and Back to live; 1440 and 390, light and dark",
      "DS-TRACE-005, DS-TRACE-006",
      drawn,
    ),
  };
}

/** What a piece's side says, on board 07. */
const SIDE: SideNow = {
  owner: PEOPLE.AM,
  engineer: PEOPLE.JT,
  money: "$47 of $120",
  pulls: [
    ["orchard-infra #88", "merged"],
    ["orchard-api #412", "open"],
    ["orchard-web #97", "open"],
  ],
  checks: [
    { name: "orchard-api's checks", state: "failed" },
    { name: "orchard-web's checks", state: "passed" },
    { name: "review", state: "passed" },
    { name: "what the brief asks for", state: "running" },
  ],
};

/** Board 07: a piece's side, its pull requests and its checks in words. */
function sideBoard(): Board {
  const drawn = everywhere((width) =>
    [
      zone(),
      width <= PHONE
        ? named(
            "on a phone: Owner, Engineer and Money in a row; then one quiet link to the pull requests and checks",
            sidePhoneNow(SIDE),
          )
        : named(
            "owner and engineer, money against its budget; its pull requests and its checks, each a row in words; a failed check alone carries the bare X",
            `<div style="max-width: var(--sheet-width)">${sideNow(SIDE)}</div>`,
          ),
      width <= PHONE
        ? ""
        : named(
            "its owner its engineer too: one row",
            `<div style="max-width: var(--sheet-width)">${sideNow({ owner: PEOPLE.RK, engineer: PEOPLE.RK, pulls: [["orchard-api #405", "merged"]], checks: [{ name: "orchard-api's checks", state: "passed" }] })}</div>`,
          ),
    ].join(""),
  );
  return {
    file: "07-pull-requests.dc.html",
    title: "07 · A piece's side",
    heading: "A piece's side",
    sub: "Who answers for the piece and what it spent; its pull requests and its checks, each a row of the kit's table, in words.",
    body: section(
      "the side at a desk, and on a phone; 1440 and 390, light and dark",
      "DS-TRACK-001, DS-STATE-001",
      drawn,
    ),
  };
}

/** Board 17: what closed, as a project's Delivered draws it. */
function closedBoard(): Board {
  const drawn = everywhere((width) =>
    [
      zone(),
      named(
        "a project's Delivered: a line a close, newest first, no caption; a landed line says nothing of how it closed, any other says how in its bold word; no mark, its place kept; the whole line the press that unfolds its pull requests, its chevron a plain mark; on a phone its key and title one line, cut",
        closedListNow(RECORD, width <= PHONE),
      ),
      named("where nothing has closed: one sentence", closedListNow([], width <= PHONE)),
    ].join(""),
  );
  return {
    file: "17-what-closed.dc.html",
    title: "17 · What closed",
    heading: "What closed",
    sub: "A project's Delivered: a line for each close of a piece, its pull requests, who closed it where a person did, and when; a revert, which reopens its piece, a line of its own.",
    body: section(
      "a project's record of what closed: landed, answered, dropped, reverted; and none; 1440 and 390, light and dark",
      "DS-TRACK-005",
      drawn,
    ),
  };
}

/** The organisation whose bar board 18 draws, Orchard's and Quarry's: an invented name. */
const ORGANISATION = "Fernhill";

/** Board 18: the frame, a press as quiet link text, and a page before anything is in it. */
function frameBoard(): Board {
  const drawn = everywhere((width) => {
    const phone = width <= PHONE;
    const more = phone
      ? '<a class="k-link k-text-m" href="#acts" aria-haspopup="menu" aria-expanded="false">More</a>'
      : '<button class="k-button k-button--quiet k-button--small" type="button" aria-haspopup="menu" aria-expanded="false">More</button>';
    return [
      zone(),
      named(
        phone
          ? "the bar on a phone: the name, Search and Settings as quiet words, the person; beneath, the places, Overview filled"
          : "the bar: the name; Search, the kit's field as a button with its key cap; Settings; the person's mark; beneath, the places, Overview filled",
        barNow(ORGANISATION, VIEWER, "overview", phone),
      ),
      named("inside a project: Projects filled", barNow(ORGANISATION, VIEWER, "projects", phone)),
      named(
        "on Settings: Settings in the ink's full weight, a rule under it; no place filled",
        barNow(ORGANISATION, VIEWER, "settings", phone),
      ),
      named(
        "a press as quiet link text, each in a line of its own: and N more, all of a list, what landed",
        `${quietLink("and 3 more", "more", false)}${quietLink("All 6\u00a0projects", "page-projects")}${quietLink("18 landed", "delivered")}`,
      ),
      named(
        phone ? "More on a phone: link text" : "More at a desk: the kit's quiet button",
        `<div class="row">${more}</div>`,
      ),
      named(
        "a page before anything is in it: one sentence and one act, on the page's ground, in no box",
        emptyNow(
          "Nothing is here yet: make a project, and ask it for its first piece.",
          "New project",
        ),
      ),
    ].join("");
  });
  return {
    file: "18-frame.dc.html",
    title: "18 · The frame",
    heading: "The frame",
    sub: "The bar: the organisation's name, Search, Settings and the person; beneath, Overview and Projects as places. A press that leads on is quiet link text; a page with nothing in it is one sentence and one act.",
    body: section(
      "the bar at each place, a press as quiet link text, More, and an empty page; 1440 and 390, light and dark",
      "DS-KIT-008, DS-SHAPE-004",
      drawn,
    ),
  };
}

/**
 * The additions of the system's own that no screen of the first release draws: each its parts or its
 * mark set, what it was, and the signed board that holds it. Their source stays, and so do their
 * classes in the sheet; they are not built for the first release.
 */
export const SET_ASIDE: readonly (readonly [string, string, string])[] = [
  [
    "k-lanes, k-lanes-head, k-lanes-head--empty, k-lane, k-lane-head, k-lane-across, k-lane-name, k-lane-cell",
    "a plan's lane across the board's columns, and an empty column as a narrow strip",
    "02-columns",
  ],
  ["k-pager", 'a phone\'s pager between two arrows, "4 of 7"', "02-columns"],
  [
    "k-board-closed",
    "the quiet line that opened a board with its done and dropped counts, each with its mark",
    "02-columns",
  ],
  [
    "k-stations, k-station, k-station--slowest, k-station-oldest, k-station-past",
    "the nine stations, the slowest marked",
    "06-stations",
  ],
  [
    "k-boundary, k-boundary--session",
    "a turn's and a session's boundary on the trace",
    "12a-trace",
  ],
  [
    "k-event-foot, k-event-sep",
    "a step's foot: its address, its timing, its tokens and cost",
    "12a-trace",
  ],
  [
    "k-checklist",
    "the checklist pinned in a box, with what the agent does now",
    "12b-trace-follow",
  ],
  ["k-follow", "follow and let go, with its two marks", "12b-trace-follow"],
  [
    "k-scrubber, k-scrubber-track, k-scrubber-turn, k-scrubber-turn--session, k-scrubber-head",
    "a piece's past replayed, marked at its turns",
    "12b-trace-follow",
  ],
  [
    "k-tracks, k-track, k-track-steps, k-track-step, k-track--gone, k-track-who, k-track-ask",
    "a pull request's track of steps, its people and its claim",
    "07-pull-requests; 16-objects-and-reach",
  ],
  [
    "k-group, k-group-head, k-group-head--sub, k-group-figures, k-group-row, k-group-row-name, k-group-member, k-table--groups, k-cell-said",
    "a table's group head that folds, stays in view and says its figures",
    "03-group-head; 00-overview",
  ],
  ["k-sent, k-sent--confirmed", "an act sending, then confirmed", "08-sending"],
  [
    "k-outcomes-head, k-outcomes-more, k-outcome-taught",
    'what closed: its caption "newest first", the press "and N more", what a piece taught',
    "17-what-closed",
  ],
  ["k-item--leads", "an ask past its wait, its edge in amber, leading", "04-needs-you"],
  ["k-keep--out", "the keep control out of reach, hatched", "16-objects-and-reach"],
  [
    "k-force",
    "what is in force for everyone, a banner on a plate at the head of every screen",
    "04-needs-you",
  ],
  [
    "STATIONS, STEPS, CHANGES, PLAN_PIECES, MILESTONES, DECISIONS, KINDS, FOLLOW, TRACE_MARKS, CHECKS",
    "the mark sets of the parts above, in marks.ts: a station's, a track's step's, a revision's change's, a plan's piece's and milestone's, a decision's, an event's kind's, follow's, the trace's own, a checklist's rings",
    "06, 07, 12a, 12b, 14, 15, 16",
  ],
];

/** Board 19: what the system holds and the first release does not draw. */
function asideBoard(): Board {
  const head = `<div class="line" style="grid-template-columns:3fr 3fr 2fr"><span class="k-caption">parts</span><span class="k-caption">what it was</span><span class="k-caption">the signed board that holds it</span></div>`;
  const lines = SET_ASIDE.map(
    // each part's name is one word, held whole on its line, as an id is (DS-TYPE-005)
    ([parts, what, where]) =>
      `<div class="line" style="grid-template-columns:3fr 3fr 2fr"><span class="k-mono-s">${parts
        .split(", ")
        .map((name) => `<span class="k-mono" style="white-space:nowrap">${esc(name)}</span>`)
        .join(
          ", ",
        )}</span><span class="prose">${esc(what)}</span><span class="k-mono-s">${esc(where)}</span></div>`,
  ).join("");
  return {
    file: "19-not-in-the-first-release.dc.html",
    title: "19 · Not in the first release",
    heading: "Not in the first release",
    sub: "Additions of this system's own that no screen of the first release draws. Their source and their classes stay; they are not built for the first release. Nothing of kinegraph's kit is set aside.",
    body: section(
      "each part, what it was, and the signed board that holds it",
      "README.md of ui",
      `${head}${lines}`,
    ),
  };
}

/** The boards after those of `firstBoards`: the frame, what is set aside, a short form, and what is in force. */
export function addedBoards(): Board[] {
  return [frameBoard(), asideBoard(), formsBoard(), inForceBoard()];
}

/** The boards of the first release's parts, by the file of each. */
export function firstBoards(): Readonly<Record<string, Board>> {
  return Object.fromEntries(
    [
      tileStatesBoard(),
      tileBoard(),
      columnsBoard(),
      projectBoard(),
      sideBoard(),
      traceBoard(),
      followBoard(),
      commentsBoard(),
      closedBoard(),
      overBoard(),
      planBoard(),
      asksBoard(),
    ].map((board) => [board.file, board]),
  );
}

// ── Over the page ─────────────────────────────────────────────────────────────────────────────

/** The person every board is read by, as their menu names them. */
const ADDRESS = "ana@fernhill.example";

/** Room under a press for its layer, which floats over the page and moves nothing of it. */
const ROOM = (height: number): string => `<div style="height: ${height}px"></div>`;

/** Returns a piece's head as its page draws it: its key and title; at a desk Pause, Take over and More, on a phone More alone. */
function pieceHead(piece: Held, more: string, phone: boolean): string {
  const acts = phone
    ? more
    : `<button class="k-button k-button--quiet k-button--small" type="button">Pause</button><button class="k-button k-button--quiet k-button--small" type="button">Take over</button>${more}`;
  return `<div class="row" style="justify-content: space-between; flex-wrap: nowrap; align-items: flex-start"><p class="k-text-m" style="margin: 0"><span class="k-mono-key">${idsHeld(piece.key)}</span>\u00a0· ${esc(piece.title)}</p><span class="row" style="flex-wrap: nowrap">${acts}</span></div>`;
}

/** What search finds for "sess" in Orchard's one list: two pieces, no plan and no project. */
const SESS: Found = {
  pieces: [PIECES.atWork, PIECES.sessionIndex].map((piece) => ({
    key: piece.key,
    title: piece.title,
    word: fourOf(piece.role) === null ? "Landed" : FOUR[fourOf(piece.role) ?? "working"],
  })),
  plans: [],
  projects: [],
};

/** Board 14: a small menu over the page, and search. */
function overBoard(): Board {
  const menus = everywhere((width) => {
    const phone = width <= PHONE;
    return [
      zone(),
      named(
        "the person's menu, under their mark: their name and address, one block of facts with a rule under it; then Sign out",
        `${barNow(ORGANISATION, VIEWER, "overview", phone, { menu: personMenu(PEOPLE[VIEWER], ADDRESS) })}${ROOM(110)}`,
      ),
      named(
        phone
          ? "a piece's More on a phone, opened: Pause and Take over first, then Restart and Close"
          : "a piece's More, opened under it at its end edge: Restart and Close",
        `${pieceHead(PIECES.atWork, floated(morePress(phone, true), moreMenu(phone), "end"), phone)}${ROOM(phone ? 170 : 90)}`,
      ),
    ].join("");
  });
  const choices = everywhere((width) => {
    const phone = width <= PHONE;
    // no screen opens the filter on a phone, so a phone draws it shut
    return [
      zone(),
      phone
        ? named("on a phone the filter shut: no screen opens it there", boardHead(false, phone))
        : named(
            "the plan filter, opened under its press at its start edge, over the board, which it moves not: All plans ticked, the project's plans, the work outside them; one plan's pieces",
            `${boardHead(true, phone)}${boardNow(columnsOf("billing"), VIEWER, phone, "needs")}`,
          ),
    ].join("");
  });
  const search = everywhere((width) => {
    const phone = width <= PHONE;
    const atRest = named(
      "at rest: the bar's field and its key; on a phone, Search",
      barNow(ORGANISATION, VIEWER, "overview", phone),
    );
    const open = phone
      ? named(
          "open on a phone: the sheet, its grip and its field, what it found, to the screen's foot",
          `<div style="padding-bottom: var(--space-32)">${searchOpenPhone(SESS, "sess")}</div>`,
        )
      : named(
          "open at a desk: what was typed in the bar's own field, what it found hanging from it, each row its words and its column's word, the first selected",
          `${barNow(ORGANISATION, VIEWER, "overview", phone, { search: searchOpenDesk(SESS, "sess") })}${ROOM(230)}`,
        );
    const nothing = phone
      ? named(
          "nothing found",
          `<div style="padding-bottom: var(--space-32)">${searchOpenPhone({ pieces: [], plans: [], projects: [] }, "invoce")}</div>`,
        )
      : named(
          "nothing found: one quiet line in the same sheet",
          `${barNow(ORGANISATION, VIEWER, "overview", phone, { search: searchOpenDesk({ pieces: [], plans: [], projects: [] }, "invoce") })}${ROOM(70)}`,
        );
    return [zone(), atRest, open, nothing].join("");
  });
  return {
    file: "14-over-the-page.dc.html",
    title: "14 · Over the page",
    heading: "Over the page",
    sub: "A small menu floats under its press and moves nothing: of acts and facts, or of choices with the one in force ticked. Search hangs from the bar's field at a desk and fills a phone.",
    body: [
      section(
        "a small menu of acts and facts: the person's, a piece's More; 1440 and 390, light and dark",
        "DS-OVER-004",
        menus,
      ),
      section(
        "a small menu of choices: the plan filter, the one in force ticked; 1440 and 390, light and dark",
        "DS-OVER-004",
        choices,
      ),
      section(
        "search: at rest, open, nothing found; 1440 and 390, light and dark",
        "DS-OVER-001, DS-OVER-002",
        search,
      ),
    ].join(""),
  };
}

/** The second step of a destroying act, Close of a piece and Remove of a member, where each was pressed. */
function secondStep(): string {
  return everywhere((width) => {
    const phone = width <= PHONE;
    return [
      zone(),
      named(
        "Close of a piece, where it was pressed: one sentence, the box for a reason, Close in the confirmation's red, Cancel",
        confirmNow({
          id: "close-why",
          says: "Closing ends its agent's work; Reopen brings it back.",
          act: "Close",
          reason: true,
          phone,
        }),
      ),
      named(
        "Remove of a member: one sentence, no reason taken",
        confirmNow({
          id: "remove",
          says: `Removing ${PEOPLE.RK} ends their tokens, and what they hold passes to ${PEOPLE.JT}.`,
          act: "Remove",
          reason: false,
          phone,
        }),
      ),
    ].join("");
  });
}

// ── An ask ────────────────────────────────────────────────────────────────────────────────────

/** Returns a piece as an ask names it: its key, a link to its page, and its title. */
function askedPiece(piece: Held): string {
  return `<a class="k-link" href="#piece"><span class="k-mono-s">${idsHeld(piece.key)}</span></a> ${esc(piece.title)}`;
}

/** Orchard's question to AM, by the one pattern. */
export function questionAsk(out = false): AskNow {
  return {
    thing: askedPiece(PIECES.question),
    wants: "your answer",
    wait: PIECES.question.clock,
    why: "How many sends in an hour before a reset link is refused?",
    answers: [{ say: "Five an hour", filled: true }, { say: "Ten an hour" }, { say: "No limit" }],
    out,
  };
}

/** Board 04: an ask, the one pattern of every page. */
function asksBoard(): Board {
  const pattern = everywhere((width) => {
    const phone = width <= PHONE;
    const signOff: AskNow = {
      thing: askedPiece(PIECES.signOff),
      wants: `${PEOPLE.JT}'s sign-off`,
      wait: PIECES.signOff.clock,
      why: "Revision 3: 6 of 6 checks green, read twice.",
      answers: [{ say: "Sign off", filled: true }, { say: "Ask for changes" }],
      to: PEOPLE.JT,
    };
    return [
      zone(),
      named(
        "on Overview: the thing, what it wants of you and its wait; one line of why; its answers, the recommended one filled; another's answers off, with whose they are",
        asksNow([askNow(questionAsk(), phone), askNow(signOff, phone)]),
      ),
      named(
        "on the thing's own page: what it wants, in bold, and its wait",
        `<ul class="k-items">${askNow({ ...questionAsk(), thing: null }, phone)}</ul>`,
      ),
    ].join("");
  });
  const answers = everywhere((width) => {
    const phone = width <= PHONE;
    const budget: AskNow = {
      thing: `<a class="k-link" href="#plan">${esc(PLANS.billing.name)}</a>`,
      wants: "your word on its budget",
      wait: "20 min",
      why: "$100 of $100 is spent, with three pieces still open. Nothing more starts until you say.",
      answers: [{ say: "Raise", filled: true }, { say: "Hold" }],
      takes: { answer: "Raise", label: "New budget", value: "150" },
    };
    const month: AskNow = {
      thing: "This month's budget",
      wants: "$2,500 of $2,500 spent",
      wait: "20 min",
      why: "No work begins until it is raised.",
      answers: [],
      command: "firstorder policy limit put --dollars-a-month 3000",
    };
    return [
      zone(),
      named(
        "its answers off, out of reach: its wait and each answer hatched",
        `<ul class="k-items">${askNow(questionAsk(true), phone)}</ul>`,
      ),
      named(
        "an answer that takes a value, pressed: in its answers' place one field, the filled act and Cancel",
        `<ul class="k-items">${askNow(budget, phone)}</ul>`,
      ),
      named(
        "an answer that is a command to copy: the command, its flags held with their values, and Copy",
        `<ul class="k-items">${askNow(month, phone)}</ul>`,
      ),
    ].join("");
  });
  return {
    file: "04-needs-you.dc.html",
    title: "04 · An ask",
    heading: "An ask",
    sub: "One pattern on every page: the thing, what it wants of its person and its wait; one line of why; its answers, the recommended one filled. Another's answers are off; out of reach they are hatched; an answer may take a value, or be a command to copy. A destroying act's second step stands where it was pressed.",
    body: [
      section(
        "the one pattern, on Overview and on the thing's own page; 1440 and 390, light and dark",
        "DS-ATTN-001, DS-ATTN-002",
        pattern,
      ),
      section(
        "its answers off, an answer that takes a value, a command to copy; 1440 and 390, light and dark",
        "DS-ATTN-002, DS-COND-001",
        answers,
      ),
      section(
        "the second step: one sentence, a reason where one is taken, the act in red, Cancel; 1440 and 390, light and dark",
        "DS-KIT-006",
        secondStep(),
      ),
    ].join(""),
  };
}

// ── A short form, and a value shown once ──────────────────────────────────────────────────────

/** Board 20: a short form where its press stood, a field's help line, and a value shown once. */
function formsBoard(): Board {
  const forms = everywhere((width) => {
    const phone = width <= PHONE;
    return [
      zone(),
      named(
        "New project, where its press stood: its field, Create and Cancel beside it",
        formNow({
          title: "New project",
          fields: [{ id: "name", label: "Name" }],
          act: "Create",
          phone,
          replacesPress: true,
        }),
      ),
      named(
        "New piece: a box for what is wanted, and a choice of plan",
        formNow({
          title: "New piece",
          fields: [
            { id: "want", label: "What do you want?", box: true },
            {
              id: "plan",
              label: "Plan",
              choices: {
                options: ["Outside any plan", PLANS.signIn.name, PLANS.billing.name],
                chosen: 0,
              },
            },
          ],
          act: "Create",
          phone,
          replacesPress: true,
        }),
      ),
      named(
        "Invite a member",
        formNow({
          title: "Invite a member",
          fields: [
            { id: "email", label: "Email" },
            {
              id: "role",
              label: "Role",
              choices: { options: ["Admin", "Engineer", "Member"], chosen: 1 },
            },
          ],
          act: "Invite",
          phone,
          replacesPress: true,
        }),
      ),
      named(
        "a field's help line: a member's role on one project, under the organisation's role",
        formNow({
          fields: [
            {
              id: "member-role",
              label: "Role",
              choices: { options: ["Admin", "Engineer", "Member"], chosen: 2 },
              help: "Engineer on Orchard",
            },
          ],
          act: "Save",
          phone,
        }),
      ),
    ].join("");
  });
  const once = everywhere((width) => {
    const phone = width <= PHONE;
    return [
      zone(),
      named(
        "an invitation's link: the sentence, the value, broken only after a slash, Copy",
        shownOnceNow(
          `No message is sent: pass this link to ${PEOPLE.MO} yourself. It is shown once.`,
          "https://app.firstorder.example/fernhill/join/4HT2-8KQW",
          phone,
        ),
      ),
      named(
        "a token",
        shownOnceNow("It is shown once.", "fo_person_fernhill_5Gm3Xr8Pd2Kq7Ty1", phone),
      ),
      named(
        "a pool's token, then the command that runs it",
        `${shownOnceNow("The pool reads its token from FIRSTORDER_TOKEN. It is shown once.", "fo_pool_fernhill_9Jc4Vn2Lw6Hs3Bz8", phone)}${shownOnceNow("Run this on a machine of the cluster that will hold the pool.", "firstorder pool run orchard-builds", phone)}`,
      ),
    ].join("");
  });
  return {
    file: "20-forms.dc.html",
    title: "20 · A short form, and a value shown once",
    heading: "A short form, and a value shown once",
    sub: "A short form is a page's state where its press stood, never a dialog: one or two fields, one filled act and Cancel beside it, at one width. A value shown once is one sentence, the value, and Copy.",
    body: [
      section(
        "a short form: its title, its fields, its act and Cancel; a field's help line; 1440 and 390, light and dark",
        "DS-KIT-004",
        forms,
      ),
      section(
        "a value shown once: the sentence, the value, Copy; 1440 and 390, light and dark",
        "DS-KIT-009",
        once,
      ),
    ].join(""),
  };
}

// ── What is in force, out of reach, still reading ─────────────────────────────────────────────

/** Board 21: the quiet lines under the bar, the one word Reading, and an ask out of reach. */
function inForceBoard(): Board {
  const drawn = everywhere((width) => {
    const phone = width <= PHONE;
    const offline = barLine(["Offline", "showing 10:02"], "Try again", phone);
    return [
      zone(),
      named(
        "paused: a quiet line under the bar, since when and by whom",
        barNow(ORGANISATION, VIEWER, "overview", phone, {
          lines: [barLine([`Paused since 09:40 by ${PEOPLE.AM}`], undefined, phone)],
        }),
      ),
      named(
        "the month spent, for a reader who is not given its ask",
        barNow(ORGANISATION, VIEWER, "overview", phone, {
          lines: [barLine(["This month's budget is spent"], undefined, phone)],
        }),
      ),
      named(
        "out of reach: the quiet line and Try again; an ask's wait and answers hatched",
        `${barNow(ORGANISATION, VIEWER, "overview", phone, { lines: [offline] })}${asksNow([askNow(questionAsk(true), phone)])}`,
      ),
      named(
        "still reading: the one word under the bar, the page's body this alone",
        `${barNow(ORGANISATION, VIEWER, "overview", phone)}${readingNow()}`,
      ),
    ].join("");
  });
  return {
    file: "21-in-force.dc.html",
    title: "21 · What is in force, out of reach, still reading",
    heading: "What is in force, out of reach, still reading",
    sub: "What holds for the whole organisation is a quiet line under the bar, never a banded plate. Out of reach, what was last read is hatched. A page not read yet says one word.",
    body: section(
      "paused, the month spent, out of reach, reading; 1440 and 390, light and dark",
      "DS-ATTN-002, DS-COND-001, DS-COND-003",
      drawn,
    ),
  };
}

// ── A plan's page and a project's ─────────────────────────────────────────────────────────────

/** Returns a page of a stream and a pane, as a plan's page lays them out at a desk: the stream two thirds, the pane a third, ruled off. */
function withPane(stream: string, pane: string): string {
  return `<div style="display: grid; grid-template-columns: minmax(0, 2fr) minmax(0, 1fr); gap: var(--space-24)"><div class="col">${stream}</div><aside class="col" style="border-left: var(--line-hair) solid var(--rule); padding-left: var(--space-16)">${pane}</aside></div>`;
}

/** Returns a piece's key, a link to its page, as a plan's stream names it. */
function keyLink(piece: Held): string {
  return `<a class="k-link" href="#piece"><span class="k-mono-s">${idsHeld(piece.key)}</span></a>`;
}

/** Faster sign-in's head, as its page draws it today. */
function signInHead(phone: boolean): string {
  return planHeadNow({
    project: "Orchard",
    title: PLANS.signIn.name,
    aim: "A returning user is signed in within a second, on every device.",
    landed: `${PLANS.signIn.done} landed`,
    said: [`next: ${PLANS.signIn.milestone.name}`, `$${PLANS.signIn.spent} of $400`],
    phone,
  });
}

/** Revision 4 of Faster sign-in, asked of AM. */
const REVISION: AskNow = {
  thing: "Revision 4",
  wants: "your acceptance",
  wait: PLANS.signIn.atPlan,
  why: "The reports move off the old column in January, so its reads can end then.",
  answers: [{ say: "Accept", filled: true }, { say: "Ask for changes" }],
};

/** What revision 4 changes. */
const REVISION_CHANGES: readonly (readonly ["+" | "−", string])[] = [
  ["+", "Read the new table only, after the reports move"],
  [
    "−",
    `<span class="k-mono-s">${idsHeld(PIECES.justStarted.key)}</span> ${esc(PIECES.justStarted.title)}`,
  ],
  ["+", "Milestone: pilot"],
];

/** Returns what the planner worked, opened under its press: its notes, each with its calls, as a piece's trace draws them. */
function plannerWork(phone: boolean): string {
  return [
    noteNow("Reading the words since revision 3", "13:05", {
      trace: true,
      folds: true,
      open: true,
      phone,
    }),
    foldNow([callNow({ verb: "read", object: "3 comments", at: "13:05" })], phone),
    noteNow("Reading what landed since revision 3", "13:12", {
      trace: true,
      folds: true,
      open: true,
      phone,
    }),
    foldNow(
      [
        callNow({ verb: "read", object: `${PIECES.sessionIndex.key}'s pull request`, at: "13:12" }),
        thoughtNow(
          "The reports still read the old column, so the new table cannot be read alone before January.",
          "13:16",
        ),
      ],
      phone,
    ),
    noteNow("Writing revision 4", "13:30", { trace: true, folds: true, open: true, phone }),
    foldNow([callNow({ verb: "handed in", object: "revision 4", at: "13:39" })], phone),
  ].join("");
}

/** Returns Faster sign-in's stream today: its days, what landed and was decided, its comments, the planner's summary, the live line. */
function signInStream(worked: string | null): string {
  return [
    `<p style="margin: 0"><a class="k-link k-text-s" href="#earlier">earlier</a></p>`,
    `<div class="k-trace">`,
    dayNow("18 Dec"),
    planLineNow(`Revision 3 · accepted by ${esc(PEOPLE.AM)}`, "10:00", true),
    dayNow("22 Dec"),
    planLineNow(`${keyLink(PIECES.sessionIndex)} landed`, "15:10", false),
    commentNow({
      who: "MO",
      name: PEOPLE.MO,
      at: "16:02",
      words: "Can the passkey go before the beta?",
      reaches: "reached the planner at 16:03",
    }),
    dayNow("Today"),
    answeredNow(
      "Keep the old column until the reports move?",
      PEOPLE.AM,
      "11:30",
      "Keep it: the reports still read it, and they move in January.",
    ),
    commentNow({
      who: "P",
      agent: true,
      name: "The planner",
      at: "13:40",
      words: `${PIECES.atWork.key} is moving sessions to the new table, and ${PIECES.justStarted.key} reads and writes both beside it. Revision 4 reads the new table only once the reports move, which drops ${PIECES.justStarted.key}, and adds the milestone pilot.`,
      worked: { took: "35 min", open: worked },
    }),
    planLiveNow("Reading the sessions tests' results", "14:15"),
    `</div>`,
  ].join("");
}

/** Returns Faster sign-in's pane: its pieces by the four columns' words, Needs a person first, an ask of the reader as its item. */
function signInPane(): string {
  const groups = (["needs", "working", "waiting", "landing"] as const)
    .map((column) => {
      const pieces = piecesOf("signIn").filter((piece) => fourOf(piece.role) === column);
      const asks = pieces.filter((piece) => saidOf(piece, VIEWER, true).mine);
      const rows = pieces
        .filter((piece) => !asks.includes(piece))
        .map((piece) => {
          const said = saidOf(piece, VIEWER, true);
          return {
            key: piece.key,
            title: piece.title,
            mark: said.mark.replace('class="k-mark ', 'class="k-mark k-mark--small '),
            said: said.words.join(" · "),
            mono: said.live,
            age: (piece.clock ?? "").split(",")[0] ?? "",
          };
        });
      return pieces.length === 0
        ? ""
        : paneGroupNow(
            FOUR[column],
            asks.map(() => paneAskNow(questionAsk())),
            rows,
          );
    })
    .filter((group) => group !== "");
  return paneNow(groups);
}

/** Faster sign-in's Brief, its lists. */
function signInBrief(): string {
  return briefNow({
    revision: `revision 3 · accepted 18 Dec 10:00 by ${PEOPLE.AM}`,
    owner: PEOPLE.MO,
    engineer: PEOPLE.AM,
    lists: [
      ["Aim", ["A returning user is signed in within a second, on every device."]],
      [
        "Done when",
        ["A sign-in answers in under a second at peak.", "A session survives a release."],
      ],
      [
        "Pieces",
        [
          `<a class="k-link" href="#brief-landed" aria-expanded="false">${PLANS.signIn.done} landed</a>`,
        ],
      ],
      ["Not doing", ["a new sign-in page"]],
      [
        "Decided",
        [
          decidedNow(
            "Keep the old column until the reports move?",
            "Keep it: the reports still read it, and they move in January.",
            `${PEOPLE.AM} · today`,
          ),
        ],
      ],
      [
        "Learned",
        RECORD.filter((one) => one.piece?.plan === "signIn" && one.taught !== undefined).map(
          (one) => `${keyLink(PIECES.sessionIndex)} ${esc(one.taught ?? "")}`,
        ),
      ],
    ],
  });
}

/** Board 15: a plan's page. */
function planBoard(): Board {
  const today = everywhere((width) => {
    const phone = width <= PHONE;
    const ask = `<ul class="k-items">${revisionAskNow(REVISION, REVISION_CHANGES, phone)}</ul>`;
    const box = commentBoxNow("Your words reach the planner before its next revision.", phone);
    const stream = `${signInStream(null)}${ask}${box}`;
    return [
      zone(),
      phone
        ? named(
            "on a phone: the head, More alone; two quiet links open the pane, Pieces with what waits on you; the stream, the ask and the box",
            `${signInHead(true)}${paneLinksNow(1)}${stream}`,
          )
        : named(
            "the head: where it stands, its title and acts, its aim, what landed, what is next and its spend; its stream by day; beside it the pane, its pieces by the board's words, an ask of yours as its item",
            `${signInHead(false)}${withPane(stream, signInPane())}`,
          ),
    ].join("");
  });
  const pane = everywhere((width) => {
    const phone = width <= PHONE;
    const sheet = (shown: string): string =>
      `<div class="k-sheet${phone ? "" : ""}" role="dialog" aria-label="${esc(PLANS.signIn.name)}"><span class="k-sheet-grip"></span>${shown}</div>`;
    const pieces = phone ? sheet(signInPane()) : signInPane();
    const brief = phone ? sheet(paneNow([signInBrief()], true)) : paneNow([signInBrief()], true);
    return [
      zone(),
      grid(width, 2, [
        named(phone ? "the pane as a sheet from its link: Pieces" : "the pane: Pieces", pieces),
        named(phone ? "the same sheet: Brief, its lists" : "the pane: Brief, its lists", brief),
      ]),
    ].join("");
  });
  return {
    file: "15-plans.dc.html",
    title: "15 · A plan's page",
    heading: "A plan's page",
    sub: "A plan's stream by day: what landed, what was decided, its comments, the planner's summary and what it worked, the live line; a revision as an ask; the box. Beside it the pane, Pieces and Brief.",
    body: [
      section(
        "Faster sign-in today: the head, the stream, a revision's ask, the box, the pane; 1440 and 390, light and dark",
        "DS-PLAN-003, DS-ATTN-001, DS-COMMENT-001, DS-COMMENT-002",
        today,
      ),
      section(
        "the pane: its pieces, and its Brief; on a phone a sheet; 1440 and 390, light and dark",
        "DS-ATTN-001, DS-OVER-001",
        pane,
      ),
    ].join(""),
  };
}

/** Board 13: a comment, the planner's work under its press, the box, and a page once closed. */
function commentsBoard(): Board {
  const drawn = everywhere((width) => {
    const phone = width <= PHONE;
    const piece = PIECES.atWork;
    const sent = `<div class="k-trace">${commentNow({ who: "AM", name: PEOPLE.AM, at: "13:59", words: "Keep the old column's writes until the release after.", reaches: "reached the agent at 13:59" })}${commentNow({ who: "AM", name: PEOPLE.AM, at: "14:20", words: "Run the backfill at the peak hour's rate.", reaches: "not yet reached" })}</div>${commentBoxNow("Your words reach the agent before it acts again.", phone)}`;
    const answered = `<div class="k-trace">${dayNow("Today")}${answeredNow("Keep the old column until the reports move?", PEOPLE.AM, "11:30", "Keep it: the reports still read it, and they move in January.")}</div>`;
    const work = `<div class="k-trace">${commentNow({ who: "P", agent: true, name: "The planner", at: "13:40", words: `Revision 4 reads the new table only once the reports move, which drops ${PIECES.justStarted.key}.`, worked: { took: "35 min", open: `<div class="k-trace">${plannerWork(phone)}</div>` } })}</div>`;
    const closedPlan = `<div class="k-trace">${commentNow({ who: "P", agent: true, name: "The planner", at: "15:30", words: "Every session is read from the new table. Next time I would price the pieces that a revision adds." })}${planLineNow("The plan closed", "15:30", false)}</div>`;
    const closedPiece = `${closedPieceHeadNow({ project: "Orchard", plan: PLANS.signIn.name, key: PIECES.sessionIndex.key, title: PIECES.sessionIndex.title, how: "Landed", when: "22 Dec 15:10", phone })}${commentBoxNow(null, phone)}`;
    return [
      zone(),
      grid(width, 2, [
        named(
          `on a piece's page: a comment that reached the agent, one not yet reached, and the box, which says where its words go (${piece.key})`,
          sent,
        ),
        named(
          "an answered question's line, under its day: the question and who answered, in bold; the answer beneath",
          answered,
        ),
      ]),
      named("the planner's summary, and what it worked opened under its press", work),
      grid(width, 2, [
        named(
          "a plan once closed: its stream ends with the planner's last words and a line",
          closedPlan,
        ),
        named(
          "a piece once closed: how and when, Reopen, and the box with Send filled",
          closedPiece,
        ),
      ]),
    ].join("");
  });
  return {
    file: "13-comments.dc.html",
    title: "13 · A comment, and what the planner worked",
    heading: "A comment, and what the planner worked",
    sub: "Who, when, the words, and whether they reached their agent; an answered question's line; the planner's summary and its worked press; the box docked under a stream; a plan and a piece once closed.",
    body: section(
      "reached and not yet reached, an answer's line, the worked press opened, the box, a closed plan and piece; 1440 and 390, light and dark",
      "DS-COMMENT-001, DS-COMMENT-002, DS-TRACE-001",
      drawn,
    ),
  };
}

/** Board 03: a project's page, its plans and its table by plan. */
function projectBoard(): Board {
  const drawn = everywhere((width) => {
    const phone = width <= PHONE;
    const plans = plansNow([
      {
        title: PLANS.signIn.name,
        progress: `${PLANS.signIn.done} landed · next: ${PLANS.signIn.milestone.name}`,
        state: "Revision 4 · your acceptance",
        mine: true,
      },
      {
        title: PLANS.billing.name,
        progress: `${PLANS.billing.done} landed · next: ${PLANS.billing.milestone.name}`,
        state: "",
        mine: false,
      },
    ]);
    const line = boardHead(false, phone, 1);
    const groups = (["signIn", "billing", "none"] as const)
      .map((plan) =>
        tableGroupNow(
          PLANS[plan].name,
          plan !== "none",
          piecesOf(plan).map((piece) => rowNow(piece, VIEWER)),
        ),
      )
      .join("");
    const said = phone
      ? "its pieces as a table, by plan: a row's state whole, wrapping where it is long"
      : "its pieces as a table: a group for each plan, its head the plan's title, a link, and its count; last the pieces outside any plan";
    return [
      zone(),
      named(
        "its Plans: each plan's title, what landed and what is next, and what it waits on, yours in amber; New plan",
        plans,
      ),
      named(said, `${line}<div class="col" style="gap: var(--space-24)">${groups}</div>`),
    ].join("");
  });
  return {
    file: "03-group-head.dc.html",
    title: "03 · A project's plans, and its table by plan",
    heading: "A project's plans, and its table by plan",
    sub: "A project's Plans section, a row a plan; its pieces as a table grouped by plan, each group's head its plan's title and its count. A head neither folds nor stays in view.",
    body: section(
      "Orchard: its Plans, and its table by plan; 1440 and 390, light and dark",
      "DS-LIST-002, DS-KIT-011",
      drawn,
    ),
  };
}
