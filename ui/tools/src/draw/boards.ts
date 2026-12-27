// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The boards of the canvas `additions`:
// the overview, a board or two for each addition with every state, light and dark, at 1440 and at
// 390, and the rules before and after. No board is over 8000 px on a side (DS-BOARD-007). Each board's post-it names the parts of
// `additions.css` that it draws, with what each is for.
import { linksBoard, phoneBoard, rulesBoard, sendingBoard } from "./boards-kit.ts";
import { objectsBoard } from "./boards-objects.ts";
import { rangesBoard, stationsBoard } from "./boards-ranges.ts";
import { askNow, asksNow } from "./first/ask.ts";
import { boardNow } from "./first/board.ts";
import { asideBoard } from "./first/boards-aside.ts";
import { asksBoard, formsBoard, inForceBoard, questionAsk } from "./first/boards-asks.ts";
import { frameBoard, overBoard } from "./first/boards-frame.ts";
import { commentsBoard, planBoard, projectBoard } from "./first/boards-page.ts";
import { closedBoard, followBoard, sideBoard, traceBoard } from "./first/boards-stream.ts";
import {
  boardHead,
  columnsBoard,
  columnsOf,
  tileBoard,
  tileStatesBoard,
  VIEWER,
} from "./first/boards-tile.ts";
import { type Board, everywhere, grid, PHONE, section, zone } from "./html.ts";
import { measure, meter } from "./parts.ts";
import { link } from "./parts-record.ts";

/** Board 00: every addition of the first release once, in its commonest state. */
function overviewBoard(): Board {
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

/** Every board of the canvas, in the order of their numbers, which begin their files' names. */
export function allBoards(): Board[] {
  return [
    overviewBoard(),
    tileStatesBoard(),
    tileBoard(),
    columnsBoard(),
    projectBoard(),
    asksBoard(),
    rangesBoard(),
    stationsBoard(),
    sideBoard(),
    sendingBoard(),
    phoneBoard(),
    rulesBoard(),
    linksBoard(),
    traceBoard(),
    followBoard(),
    commentsBoard(),
    overBoard(),
    planBoard(),
    objectsBoard(),
    closedBoard(),
    frameBoard(),
    asideBoard(),
    formsBoard(),
    inForceBoard(),
  ];
}
