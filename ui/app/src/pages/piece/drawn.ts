// SPDX-License-Identifier: Apache-2.0
// What each part of a piece's page is drawn from: the port, the page's width and what the page holds.
import { bringing, type Follows, following, type Width } from "firstorder-kit/text";

import type { Holding } from "../../shell/holding.tsx";
import type { Answer } from "../../shell/port.ts";
import type { Acts, Asking, NoPiece, Piece, PiecePort } from "./port.ts";

/** A part takes the size of its buttons at each width, and how a text that hides characters is drawn, with the rest of what it is drawn from. */
export { BUTTONS } from "../../shell/fit.ts";
export { hiddenIn, namedIn, shownOf } from "../../shell/hidden.tsx";

/** What the reader had the page bring in last, by a press or by the address that they opened, and what gives that the focus, once: a page that is read again by itself gives it to nothing. An ask comes `again` by the press that reads it again; and what stands `next` follows an answer that took its ask away. */
interface Brought {
  readonly what: "ask" | "again" | "next" | "brief" | "earlier";
  readonly follows: Follows;
}

/** What the page holds: what stands open, and what the reader wrote and has not sent. */
export interface Held {
  /** The menu More. */
  readonly menu: boolean;
  /** The whole of the brief. */
  readonly brief: boolean;
  /** The names of the characters that the brief hides, which the ask for a yes to it counts. */
  readonly hidden: boolean;
  /** The lines that it leaves out at first. */
  readonly earlier: boolean;
  /** On a phone, the checks or the evidence. */
  readonly proof: boolean;
  /** The second step of Close. */
  readonly closing: boolean;
  /** The words of the comment's box. */
  readonly words: string;
  /** Why it is closed. */
  readonly why: string;
  readonly brought?: Brought;
}

/** What the page holds at first, where nobody asked for anything of it. */
export const AT_FIRST: Held = {
  menu: false,
  brief: false,
  hidden: false,
  earlier: false,
  proof: false,
  closing: false,
  words: "",
  why: "",
};

/** Returns what the page is to hold as the reader has it bring in something, which then takes the focus. */
export function brings(what: Brought["what"]): Pick<Held, "brought"> {
  return { brought: { what, follows: bringing() } };
}

/** Returns what the page is to hold once an act of an ask's is done: what stands next takes the focus, where the ask went with what had it. */
export function leaves(): Pick<Held, "brought"> {
  return { brought: { what: "next", follows: following() } };
}

/** Returns what the page holds as it is opened, at the ask that its address names, where it names one that waits. */
export function opening(): Held {
  return { ...AT_FIRST, ...brings("ask") };
}

/** Returns what gives a part the focus, where it is what the reader had the page bring in last. */
export function focusOf({ brought }: Held, what: Brought["what"]): Follows | undefined {
  return brought?.what === what ? brought.follows : undefined;
}

/** Where on the page an act is taken. An ask has a place of its own, by its id: what became of its answer is never said of the ask that the next port brings. */
export type ActPlace = "head" | "closing" | "comment" | `ask ${Asking["ask"]}`;

/** Returns what moves the presses of the page as it comes, goes or changes: the line under the bar, which stands over them all, each act that the piece takes, by its name, and the ask. */
export function rowsOf(port: PiecePort | NoPiece): readonly string[] {
  const line = port.inForce?.kind ?? "";
  return port.piece === undefined
    ? [line]
    : [line, ...Object.keys(port.acts), askOf(port.piece)?.ask ?? ""];
}

/** Returns what closes the piece, while the second step of Close is drawn; and nothing while it is not, as where the port gives no Close. */
export function closingOf({ port, holding }: Omit<Drawn, "width">): Acts["close"] | undefined {
  return holding.held.closing ? port.acts.close : undefined;
}

/** Returns where on the page an act can be taken now: what became of one that was taken elsewhere is told under the head. */
export function placesOf({ port, holding }: Omit<Drawn, "width">): readonly ActPlace[] {
  const { piece, acts } = port;
  const ask = askOf(piece);
  const places: ActPlace[] = ["head"];
  if (closingOf({ port, holding }) !== undefined) {
    places.push("closing");
  }
  if (acts.comment !== undefined) {
    places.push("comment");
  }
  return ask === undefined ? places : [...places, `ask ${ask.ask}`];
}

/** What each part of the page is drawn from. */
export interface Drawn {
  readonly port: PiecePort;
  readonly width: Width;
  readonly holding: Holding<Held, ActPlace>;
}

/** Returns the press of an act, by itself in a list; and none where the port does not give the act. */
export function where<Act>(act: Act | undefined, press: (act: Act) => Answer): readonly Answer[] {
  return act === undefined ? [] : [press(act)];
}

/** Returns what the page asks its reader: the ask that it was opened at, or else the one that the piece asks. */
export function askOf({ opened, asks }: Piece): Asking | undefined {
  return opened ?? asks;
}

/** Returns whether a piece waits for its reader, and not for somebody else to answer what it asks. */
export function waits(piece: Piece): boolean {
  const ask = askOf(piece);
  return ask !== undefined && ask.whose === undefined;
}
