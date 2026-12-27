// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The canvas's boards of a piece's tile (01a, 01b) and
// of a project's columns (02).
import { type Held, OPEN, PIECES, type PlanKey, PLANS } from "../content.ts";
import { type Board, everywhere, grid, named, PHONE, postit, section, zone } from "../html.ts";
import { closedCounts } from "../record.ts";
import { two } from "../second.ts";
import { filterNow } from "./bar.ts";
import { boardNow, type ColumnNow, headNow, quietLink, rowNow, tileNow } from "./board.ts";
import { FOUR, type Four, fourOf } from "./said.ts";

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
  return Object.keys(FOUR)
    .filter((name): name is Four => name in FOUR)
    .map((column) => ({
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
export function tileStatesBoard(): Board {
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
export function tileBoard(): Board {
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
export function columnsBoard(): Board {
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
