// SPDX-License-Identifier: Apache-2.0
// What each part of a piece's page is drawn from: the port, the page's width and what the page holds.
import type { Width } from "firstorder-kit/text";

import type { Holding } from "../../shell/holding.tsx";
import type { PiecePort, Standing } from "./port.ts";

/** A part takes the size of its buttons at each width with the rest of what it is drawn from. */
export { BUTTONS } from "../../shell/fit.ts";

/** What the page holds: what stands open, and what the reader wrote and has not sent. */
export interface Held {
  /** The menu More. */
  readonly menu: boolean;
  /** The whole of the brief. */
  readonly brief: boolean;
  /** On a phone, the lines that it leaves out at first. */
  readonly earlier: boolean;
  /** On a phone, the checks or the evidence. */
  readonly proof: boolean;
  /** The second step of Close. */
  readonly closing: boolean;
  /** The words of the comment's box. */
  readonly words: string;
  /** Why it is closed. */
  readonly why: string;
}

/** What the page holds at first. */
export const AT_FIRST: Held = {
  menu: false,
  brief: false,
  earlier: false,
  proof: false,
  closing: false,
  words: "",
  why: "",
};

/** Where on the page an act is taken. */
export type ActPlace = "head" | "ask" | "closing" | "comment";

/** What each part of the page is drawn from. */
export interface Drawn {
  readonly port: PiecePort;
  readonly width: Width;
  readonly holding: Holding<Held, ActPlace>;
}

/** Returns whether a piece waits for its reader. */
export function waits({ kind }: Standing): boolean {
  return kind === "question" || kind === "brief" || kind === "quarantined";
}
