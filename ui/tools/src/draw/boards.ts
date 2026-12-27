// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The boards of the canvas `additions`:
// the overview, a board or two for each addition with every state, light and dark, at 1440 and at
// 390, and the rules before and after. No board is over 8000 px on a side (DS-BOARD-007). Each board's post-it names the parts of
// `additions.css` that it draws, with what each is for.
import { linksBoard, phoneBoard, rulesBoard, sendingBoard } from "./boards-kit.ts";
import { objectsBoard } from "./boards-objects.ts";
import { rangesBoard, stationsBoard } from "./boards-ranges.ts";
import { asksBoard, formsBoard, inForceBoard } from "./first/boards-asks.ts";
import { frameBoard, overBoard } from "./first/boards-frame.ts";
import { commentsBoard, planBoard, projectBoard } from "./first/boards-page.ts";
import { closedBoard, followBoard, sideBoard, traceBoard } from "./first/boards-stream.ts";
import { columnsBoard, tileBoard, tileStatesBoard } from "./first/boards-tile.ts";
import { asideBoard, overviewBoard } from "./first/boards-whole.ts";
import { type Board } from "./html.ts";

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
