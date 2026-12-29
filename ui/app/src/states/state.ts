// SPDX-License-Identifier: Apache-2.0
// A page in one of its states, as the check `screens` opens it.
import type { ReactNode } from "react";

/** A page in a state that a signed board draws, with invented data in place of the server's. */
export interface State {
  /** The page's folder and the state, as `piece/question`: the part of the address after `#`. */
  readonly name: string;
  /** The board that the state is held to, by its file's name up to its width: `piece-16-question`. */
  readonly board: string;
  /** Draws the page in the state. */
  readonly draw: () => ReactNode;
}

/** No page has the state that the address names. */
export class NoState extends Error {}
