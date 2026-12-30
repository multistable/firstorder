// SPDX-License-Identifier: Apache-2.0
// What each part of a piece's page is drawn from: the port, the window's size and what the page holds.
import type { Size } from "firstorder-kit/action";

import type { Fit } from "../../shell/fit.ts";
import type { Holding } from "../../shell/holding.tsx";
import type { PiecePort, Standing } from "./port.ts";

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
export type Place = "head" | "ask" | "closing" | "comment";

/** What each part of the page is drawn from. */
export interface Drawn {
  readonly port: PiecePort;
  readonly size: Fit["size"];
  readonly holding: Holding<Held, Place>;
}

/** The size of a button in each layout. */
export const BUTTONS: Readonly<Record<Fit["size"], Size>> = { desk: "small", phone: "regular" };

/** Returns whether a piece waits for its reader. */
export function waits({ kind }: Standing): boolean {
  return kind === "question" || kind === "brief" || kind === "quarantined";
}
