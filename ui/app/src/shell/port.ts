// SPDX-License-Identifier: Apache-2.0
// What the ports of the pages share: the facts of the frame round each, an answer that a question offers,
// with the press that a page draws an answer as, and how an act ends.
import type { ButtonLook } from "firstorder-kit/action";
import type { Addresses } from "firstorder-kit/frame";
import type { RefusalDrawn } from "firstorder-kit/refusal";

/** What every page's port gives its frame. */
export interface FramePort {
  /** The organisation's name, or nothing until the server said whose page it is. */
  readonly organisation: string | undefined;
  /** The name of the person who reads the page, or their address where they have none; nothing until the server said who they are. */
  readonly reader: string | undefined;
  /** The zone that instants are said in. */
  readonly zone: string;
  /**
   * The instant by which a day is today and a wait has its length: when the port's facts were last known to be
   * right, or a later one while the server is out of reach.
   */
  readonly now: string;
  /** Where the bar leads, of a page whose bar leads elsewhere than to the pages that are built: the signed boards' leads to each. */
  readonly leads?: Addresses;
  /** Finds pieces by their key and their title. Absent where nothing finds one: the bar has no Search then. */
  readonly search?: ((words: string) => Promise<readonly Found[] | RefusalDrawn>) | undefined;
  /** What is in force for everyone, where something is. */
  readonly inForce?: InForce;
  /** Reads what the page shows once more, which is a new port, as the reader asked at a place on the page: what stands there is then as they see it anew. Given where the page can be read again while it stands open. */
  readonly readAgain?: (at: string) => void;
}

/** What is in force for everyone on every page (DS-ATTN-002). */
export type InForce =
  /** The organisation is paused, by the person named. */
  | { readonly kind: "paused"; readonly since: string; readonly by: string }
  /** The server cannot be reached, and the page keeps what it `read` last, at that instant, or has nothing to keep (DS-COND-001). What `tryAgain` reads is a new port. */
  | {
      readonly kind: "out-of-reach";
      readonly read: string | undefined;
      readonly tryAgain: () => void;
    };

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
  /** Said of a cause that goes by itself, as another act that is on its way. */
  readonly passes?: true;
}

/** An answer as a page draws it, or another act: the word on its press, its look and what the press does. The recommended answer is drawn as the person's own. */
export interface Answer {
  readonly word: string;
  /** What tells it from those beside it, where that is not its word: two that take turns in one place are one press by it, which keeps the focus. */
  readonly name?: string;
  readonly look: ButtonLook;
  readonly press: () => void;
  /** Why the reader may not take it, where they may not: it is drawn in its place, off, with this beneath (DS-KIT-002). */
  readonly off?: Off | undefined;
  /** Whether it cannot be sent now, since the server is out of reach: it is drawn in its place, hatched (DS-COND-001). What sends nothing, as what opens or shuts a step, says none. */
  readonly out?: boolean;
}

/** The refusal of an act, as the server wrote it. */
export interface Refused extends RefusalDrawn {
  /** The key that the act was sent under, where it may have been written all the same, since no answer came or the one that came says to try again. A comment's is its id too, so that a page which shows that comment tells by it that the act is done. */
  readonly key?: string;
}

/** How an act of a port ends: done, or refused. It never throws. */
export type Done = Promise<"done" | Refused>;
