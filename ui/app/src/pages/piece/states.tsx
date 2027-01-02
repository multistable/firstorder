// SPDX-License-Identifier: Apache-2.0
// The page of a piece in each state that a signed board draws, for the check `screens`.
import type { State } from "../../states/state.ts";
import {
  actsOff,
  answered,
  atWork,
  brief,
  commentSent,
  hiding,
  inLine,
  paused,
  question,
  takenOver,
  unhidden,
  waiting,
} from "./invented.ts";
import { PiecePage } from "./piece.tsx";

/**
 * Every state of the page, each with its board. Two signed boards are none of them, and its tests hold the page to
 * the one. `piece-80-held-by-a-tag` draws the last two of three lines of what happened on a phone, where the page
 * draws the three. `piece-34-quarantined` asks the reader to clear a piece that was put aside, which is an act on the
 * piece's tag and none of the page's: the page draws a tag that holds it as the former does.
 */
export const states: readonly State[] = [
  {
    name: "piece/at-work",
    board: "piece-10-at-work",
    draw: () => <PiecePage port={atWork} />,
  },
  {
    name: "piece/comment-sent",
    board: "piece-22-comment-sent",
    draw: () => <PiecePage port={commentSent} />,
  },
  {
    name: "piece/acts-off",
    board: "piece-74-acts-off",
    draw: () => <PiecePage port={actsOff} />,
  },
  {
    name: "piece/question",
    board: "piece-16-question",
    draw: () => <PiecePage port={question} />,
  },
  {
    name: "piece/waiting",
    board: "piece-24-waiting",
    draw: () => <PiecePage port={waiting} />,
  },
  {
    name: "piece/why",
    board: "piece-50-why",
    draw: () => <PiecePage port={inLine} />,
  },
  { name: "piece/brief", board: "piece-26-brief", draw: () => <PiecePage port={brief} /> },
  { name: "piece/hidden", board: "piece-46-hidden", draw: () => <PiecePage port={hiding} /> },
  {
    name: "piece/hidden-shown",
    board: "piece-48-hidden-shown",
    draw: () => <PiecePage port={hiding} holds={unhidden} />,
  },
  { name: "piece/paused", board: "piece-30-paused", draw: () => <PiecePage port={paused} /> },
  {
    name: "piece/taken-over",
    board: "piece-32-taken-over",
    draw: () => <PiecePage port={takenOver} />,
  },
  {
    name: "piece/answered",
    board: "piece-36-answered",
    draw: () => <PiecePage port={answered} />,
  },
];
