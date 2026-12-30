// SPDX-License-Identifier: Apache-2.0
// What the piece's page draws or does and the server answers in no way that the TypeScript client
// has. While this holds anything the page is not built for a reader and no link leads to it: the app
// has no value of this type to give the adapter. A field goes with the change that answers it.
//
// Restart and the trace are not among them, since the page stands without either: the adapter gives no
// `restart`, and says that the work is not traced, so that the page draws neither.
import type { Within } from "firstorder-kit/frame";

import type { Done, FramePort } from "../../../shell/port.ts";

/** What the adapter cannot read, nor ask for. */
export interface Lacking {
  /** The actor that reads the page: nothing says whom a caller's token stands for. */
  readonly reader: string;
  /** A person's name, by their actor's id: no endpoint reads the organisation's people. */
  readonly name: (actor: string) => string;
  /** What holds the piece: a card names its board by id, no endpoint reads a board's name, and no field of a card names its plan. */
  readonly within: readonly Within[];
  /** The money, in whole dollars, which no card's view holds. */
  readonly spend: number;
  readonly limit: number;
  /** Why the platform stopped it: the tag that says it is stopped holds no words. */
  readonly stopped: string;
  /** Where the last work of the agent is saved, once a person took the piece over. */
  readonly saved: string;
  /** What an answer rests on: how a card closed is said in words alone. */
  readonly evidence: readonly string[];
  /** When a comment, or an answer, reached the agent, by the comment's id or the ask's: no line says that it did. */
  readonly reached: (words: string) => string | undefined;
  /** Finds pieces: no endpoint lists cards. */
  readonly search: FramePort["search"];
  /** No command pauses a card. A pause is no tag, though the tag `paused` says that one was made. */
  readonly pause: () => Done;
  readonly resume: () => Done;
  /** No command clears a quarantine. */
  readonly clear: () => Done;
}
