// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The canvas's boards of a piece's side (07),
// its trace (12a, 12b) and what closed (17).
import { PEOPLE } from "../content.ts";
import { type Board, esc, everywhere, grid, named, PHONE, section, zone } from "../html.ts";
import { RECORD } from "../record.ts";
import { closedListNow, type SideNow, sideNow, sidePhoneNow } from "./side.ts";
import {
  callNow,
  type Entry,
  foldNow,
  followNow,
  noteNow,
  switchNow,
  thoughtNow,
  workingNow,
} from "./stream.ts";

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
export function traceBoard(): Board {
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
export function followBoard(): Board {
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
export function sideBoard(): Board {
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
export function closedBoard(): Board {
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
