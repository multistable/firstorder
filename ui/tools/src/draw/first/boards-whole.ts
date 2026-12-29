// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The canvas's two boards of the whole system:
// every addition of the first release once (00), and what that release does not draw (19).
import { type Board, esc, everywhere, grid, PHONE, section, zone } from "../html.ts";
import { measure, meter } from "../parts.ts";
import { link } from "../parts-record.ts";
import { askNow, asksNow } from "./ask.ts";
import { boardNow } from "./board.ts";
import { questionAsk } from "./boards-asks.ts";
import { boardHead, columnsOf, VIEWER } from "./boards-tile.ts";

/** Board 00: every addition of the first release once, in its commonest state. */
export function overviewBoard(): Board {
  const drawn = everywhere((width) =>
    [
      zone(),
      // Needs you, one ask by the one pattern
      asksNow([askNow(questionAsk(), width <= PHONE)]),
      // Orchard's board, one plan's pieces: its head, with what landed at its end, and its four columns
      boardHead(false, width <= PHONE),
      boardNow(columnsOf("signIn"), VIEWER, width <= PHONE, "working"),
      grid(width, 2, [
        measure(meter(35, 0, 80), "$880 of $2,500"),
        measure(meter(100, 0, 33), "6 h, 4 h past its 2 h"),
      ]),
      `<p class="k-text-m">Waits on ${link("OR-129", "piece-OR-129")}'s sign-off.</p>`,
    ].join(""),
  );
  return {
    file: "00-overview.dc.html",
    title: "00 · Overview",
    heading: "Additions to the system",
    sub: "Every addition once, in its commonest state, at 1440 and 390, light and dark.",
    body: section(
      "every addition of the first release once: of Needs you, one ask; Orchard's board of four columns, one plan's pieces, its filter, what landed at its head's end; two meters; a link",
      "boards 01a to 09, 11, 18, 20 and 21; what is set aside, board 19",
      drawn,
    ),
  };
}

/**
 * The additions of the system's own that no screen of the first release draws: each its parts or its
 * mark set, what it was, and where it was signed. A part that a board still draws, or that a rule
 * still asks for, keeps its classes; the others have left the sheet, and the history keeps them. The
 * mark sets of the last row stay in `marks.ts`.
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
  ["k-item--leads", "an ask past its wait, a thick edge at its left, leading", "04-needs-you"],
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
export function asideBoard(): Board {
  const head = `<div class="line" style="grid-template-columns:3fr 3fr 2fr"><span class="k-caption">parts</span><span class="k-caption">what it was</span><span class="k-caption">where it was signed</span></div>`;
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
    sub: "Additions of this system's own that no screen of the first release draws. A part that a board still draws, or that a rule still asks for, keeps its classes; the others have left the sheet, and the repository's history keeps them. Nothing of kinegraph's kit is set aside.",
    body: section(
      "each part, what it was, and where it was signed",
      "README.md of ui",
      `${head}${lines}`,
    ),
  };
}
