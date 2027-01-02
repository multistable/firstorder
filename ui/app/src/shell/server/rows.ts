// SPDX-License-Identifier: Apache-2.0
// What a yes is to, on each page that asks for one: what stood there when its reader was asked.
import type { Committed } from "firstorder/contracts/committed";

import type { Send } from "./calls.ts";

/** What the reader was asked about as a row of theirs came: the revision of its card, and that of the card's brief where one was read. */
export interface AskedAt {
  readonly card: string;
  readonly revision: number;
  readonly brief: number | undefined;
}

/** What is asked about in each row of a page, by the page's name for the row. */
export type AskedIn = ReadonlyMap<string, AskedAt>;

/**
 * Keeps what the reader was asked about in each row of a page, for as long as the page is theirs: a yes is to
 * what stood there as they were asked. A page that is read again by itself draws the same row, whatever was
 * written about its card meanwhile, so a yes that took up the revision of the last reading would be to what they
 * never saw. The row takes another in two cases alone. Where the reader asked to read it again, it takes what the
 * reading after that gives. Where an act of their own on its card was written, it moves over the lines that this
 * wrote, and over no other: one before which somebody else wrote stays where its reader was shown it, and the server
 * refuses a yes that is sent from there.
 */
export class Rows {
  #rows: AskedIn = new Map();
  /** The rows that the reader asked to read again, whose reading is still to come. */
  readonly #again = new Set<string>();

  /** Is told that the reader asked to read a row again. */
  readonly looksAgain = (name: string): void => {
    this.#again.add(name);
  };

  /** Returns what sends a page's acts, and moves each row over the lines that an act on its card wrote. */
  readonly telling =
    (send: Send): Send =>
    (command, to, sent, call) =>
      send(command, to, sent, async (at, held) => {
        const answer = await call(at, held);
        if (answer.ok) {
          this.#wrote(to.card, answer.result);
        }
        return answer;
      });

  /** Moves the rows of a card over the lines that an act of the reader's own wrote, where these follow the last that the row's reader was shown. A revision counts the card's lines, so the act's own, taken from the revision that it left the card at, say where the card stood before it. */
  #wrote(card: string, { revision, seqs }: Committed): void {
    const before = revision - seqs.length;
    this.#rows = new Map(
      [...this.#rows].map(([name, at]) => [
        name,
        at.card === card && at.revision === before ? { ...at, revision } : at,
      ]),
    );
  }

  /** Begins a reading, and returns what takes the rows once they were read, and gives each with what the reader was asked about. A row that they ask to read again after the reading began is left for the next. */
  readonly reading = (): ((read: AskedIn) => AskedIn) => {
    const again = new Set(this.#again);
    return (read) => {
      this.#rows = new Map(
        [...read].map(([name, at]) => {
          const before = again.has(name) ? undefined : this.#rows.get(name);
          return [name, { ...at, ...before, brief: before?.brief ?? at.brief }];
        }),
      );
      for (const name of again) {
        this.#again.delete(name);
      }
      return this.#rows;
    };
  };
}
