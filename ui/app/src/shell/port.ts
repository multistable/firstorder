// SPDX-License-Identifier: Apache-2.0
// What the port of every page shares: the facts of the frame round it, and how an act of it ends.
import type { RefusalDrawn } from "firstorder-kit/refusal";

/** What every page's port gives its frame. */
export interface FramePort {
  readonly organisation: string;
  /** The name of the person who reads the page. */
  readonly reader: string;
  /** The zone that instants are said in. */
  readonly zone: string;
  /** The instant that the port's facts were read at, by which a day is today and a wait has its length. */
  readonly now: string;
  /** Finds pieces by their key and their title. */
  readonly search: (words: string) => Promise<readonly Found[] | RefusalDrawn>;
}

/** A piece that a search found. */
export interface Found {
  readonly key: string;
  readonly title: string;
}

/** How an act of a port ends: done, or refused, as the server wrote it. It never throws. */
export type Done = Promise<"done" | RefusalDrawn>;
