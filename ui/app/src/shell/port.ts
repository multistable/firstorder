// SPDX-License-Identifier: Apache-2.0
// What the ports of the pages share: the facts of the frame round each, an answer that a question offers,
// with the press that a page draws an answer as, and how an act ends.
import type { ButtonLook } from "firstorder-kit/action";
import type { RefusalDrawn } from "firstorder-kit/refusal";

/** What every page's port gives its frame. */
export interface FramePort {
  readonly organisation: string;
  /** The name of the person who reads the page. */
  readonly reader: string;
  /** The zone that instants are said in. */
  readonly zone: string;
  /**
   * The instant by which a day is today and a wait has its length: when the port's facts were read, or a
   * later one while the server is out of reach.
   */
  readonly now: string;
  /** Finds pieces by their key and their title. */
  readonly search: (words: string) => Promise<readonly Found[] | RefusalDrawn>;
  /** What is in force for everyone, where something is. */
  readonly inForce?: InForce;
  /** Reads what the page shows once more, which is a new port. Given where the page can be read again while it stands open. */
  readonly readAgain?: () => void;
}

/** What is in force for everyone on every page (DS-ATTN-002). */
export type InForce =
  /** The organisation is paused, by the person named. */
  | { readonly kind: "paused"; readonly since: string; readonly by: string }
  /** The server cannot be reached, and the page keeps what it last read (DS-COND-001). What `tryAgain` reads is a new port. */
  | { readonly kind: "out-of-reach"; readonly read: string; readonly tryAgain: () => void };

/** A piece that a search found. */
export interface Found {
  readonly key: string;
  readonly title: string;
}

/** An answer that a question offers. */
export interface Option {
  readonly option: string;
  readonly says: string;
  /** Whether whoever asked recommends it. */
  readonly recommended: boolean;
}

/** Why the reader may not take an act: the cause, as a sentence whose end is still to come, and what ends it, the word for the act. So acts that stand side by side with one cause are said in one sentence. */
export interface Off {
  readonly cause: string;
  readonly act: string;
}

/** An answer as a page draws it, or another act: the word on its press, its look and what the press does. The recommended answer is drawn as the person's own. */
export interface Answer {
  readonly word: string;
  readonly look: ButtonLook;
  readonly press: () => void;
  /** Why the reader may not take it, where they may not: it is drawn in its place, off, with this beneath (DS-KIT-002). */
  readonly off?: Off | undefined;
}

/** How an act of a port ends: done, or refused, as the server wrote it. It never throws. */
export type Done = Promise<"done" | RefusalDrawn>;
