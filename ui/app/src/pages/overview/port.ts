// SPDX-License-Identifier: Apache-2.0
// The port of Overview: what waits for its reader, how many pieces of each project stand where, and the
// answers that the page takes. The data of the signed boards stand behind it for the check, and the
// TypeScript client's calls for the app. A fact is a value, and the page finds the words for it. What a
// person or an agent wrote is passed as it was written.
import type { Thing } from "firstorder-kit/ask";

import type { Done, FramePort, Option } from "../../shell/port.ts";

/** The page's port. New facts are a new port. */
export interface OverviewPort extends FramePort {
  readonly stands: Stands;
  readonly acts: Acts;
}

/** How the page stands. Each has a signed board. */
export type Stands =
  /** It is being read for the first time. */
  | { readonly kind: "reading" }
  /**
   * No piece was ever at work. `connect` says what to do about it where no repository is connected and the
   * reader may connect one: `at` is where that is done, and `project` can take its first piece then.
   */
  | {
      readonly kind: "first-day";
      readonly connect?: { readonly project: string; readonly at: string };
    }
  | Today;

/** How the work stands today. */
export interface Today {
  readonly kind: "today";
  /** Every ask that waits for the reader and that the page has the words of, the oldest first. */
  readonly asks: readonly Asked[];
  /** That something else waits for the reader, whose words they are not shown or the server does not read. No signed board says it, so the page does not; but neither does it say that nothing needs them. */
  readonly unsaid?: true;
  /** Each project of the reader's that has an open piece, in any order. */
  readonly projects: readonly Project[];
}

/** An ask that waits for the reader. */
export interface Asked {
  /** The page's name for it, by which the page keeps its place and takes each act on it. No two asks of a page have one name. It is not the ask's id, which another card's ask may have too. */
  readonly ask: string;
  /** The card that it stands on, by its id: two asks of a page may be of one. */
  readonly card: string;
  /** The project that it is of, by its id. */
  readonly project: string;
  readonly thing: Thing;
  readonly wants: Wants;
  readonly asked: string;
  /** Its question, or its reason, in one line. */
  readonly says: string;
}

/** What an ask wants of the reader. Each has a signed board, which draws its presses; one that the page has no act for is drawn by its words, with no press. */
export type Wants =
  /** Their sign-off of what a piece made. */
  | { readonly kind: "sign-off" }
  /** Their acceptance of a piece's brief, or of a plan as it was revised. Where the server does not read the piece, it is `unread`, and takes no yes here. */
  | { readonly kind: "acceptance"; readonly unread?: true }
  /** Their word on a piece that spent its budget, which they may raise to a sum in whole dollars. */
  | { readonly kind: "budget"; readonly to: number }
  /** Their answer, one of those that it offers. It offers none where words of their own would answer it, or something that the page does not know. */
  | { readonly kind: "question"; readonly options: readonly Option[] }
  /** Their word on what an agent wrote, which is held until they pass it on. */
  | { readonly kind: "held" };

/** A project, and how many of its open pieces stand where. It has the address of its page where that is built. */
export interface Project {
  readonly project: string;
  readonly name: string;
  readonly href?: string;
  readonly waiting: number;
  readonly working: number;
  /** How many need a person, the reader or another. */
  readonly person: number;
  readonly landing: number;
}

/** What the page may do about an ask, by the page's name for it: each is one call, and gives the server's refusal where there is one. An act that is absent has no press. */
export interface Acts {
  /** Signs off the piece as it stood when the reader was asked: as its row first came, or as they read it again since. It is refused where anyone else wrote about the piece since. */
  readonly signOff: (ask: string) => Done;
  /** Accepts the brief as it stood when the reader was asked, in the same way. It is refused where the brief was written anew since. */
  readonly accept: (ask: string) => Done;
  /** Raises the budget to the sum that the ask names. No command does yet. */
  readonly raise?: (ask: string) => Done;
  /** Takes over the piece that the ask is about. */
  readonly takeOver: (ask: string) => Done;
  readonly answer: (ask: string, option: string) => Done;
  /** Passes on what an agent wrote, as it was written. This page sends no such call yet. */
  readonly passOn?: (ask: string) => Done;
  /** Opens where the reader writes what is to change, or how a held text is to read. The signed boards draw the press, and none draws what it opens, so the boards' own data alone give it. */
  readonly write?: (ask: string) => void;
}
