// SPDX-License-Identifier: Apache-2.0
// The page of a piece in each state that a signed board draws, for the check `screens`.
import type { State } from "../../states/state.ts";
import {
  answered,
  atWork,
  brief,
  commentSent,
  inLine,
  paused,
  question,
  takenOver,
  waiting,
} from "./invented.ts";
import { PiecePage } from "./piece.tsx";

/**
 * Every state of the page, each with its board. One signed board is none of them, `piece-34-quarantined`: it
 * asks the reader to clear a piece that was put aside, which is an act on the piece's tag and none of the
 * page's. The page says in the server's words that the tag keeps agents off, and asks for nothing; its tests
 * hold the rest of it to that board.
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
