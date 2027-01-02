// SPDX-License-Identifier: Apache-2.0
// The adapter of a piece's page: its facts, by the calls of the TypeScript client, and the calls that keep them
// right. It reads who reads the page, then the card and everything about it. What the server does not say is
// absent from the port, and the page draws nothing in its place.
import * as cards from "firstorder/api/cards";
import type { Credentials } from "firstorder/send";

import type { Calls, Kept } from "../../../shell/server/again.ts";
import { answered, inTime, isOfTheCard, isRefused, written } from "../../../shell/server/calls.ts";
import { readFor } from "../../../shell/server/reader.ts";
import type { Acts, Asking, NoPiece, PiecePort } from "../port.ts";
import { pieceFrom } from "./facts.ts";
import { mayOf } from "./may.ts";
import { type PieceRead, readPiece } from "./read.ts";
import { asksOf, openedAt } from "./standing.ts";

/** The facts of the page: its port, but for what it has of its being read again. */
export type Facts = Omit<PiecePort, keyof Kept> | Omit<NoPiece, keyof Kept>;

/** Which piece a page is of, by its key; and the id of the ask that the page's address names, where it names one. */
export interface At {
  readonly piece: string;
  readonly ask?: string | undefined;
}

/** Returns what the page may do on a piece as it was read, and on the ask that it draws. */
export type Acting = (read: PieceRead, ask: Asking | undefined) => Partial<Acts>;

/** Gives no act: the page is to be read. */
function none(): Partial<Acts> {
  return {};
}

/**
 * Returns the facts of the page while nothing at all is read, and the calls that keep it right, all of them of
 * one reader. A refusal of the card alone, as of one that is not there, is a fact of the page, and is drawn as the
 * server wrote it; any other ends the reading, and the page keeps what it has. Once nobody is signed in `leave` is
 * called, with the organisation whose page it was, where that was ever known. The page takes the acts that
 * `acting` gives. The ask that the address names is looked for until it is found not to wait for the reader: one
 * that comes to wait for them later comes as any.
 */
export function pieceOf(
  credentials: Credentials,
  { piece: key, ask: named }: At,
  leave: (organisation: string | undefined) => void,
  acting: Acting = none,
): { readonly first: Facts; readonly calls: Omit<Calls<Facts>, "another"> } {
  const { first, reader, calls } = readFor<Facts>(credentials, leave, (_org, frame) => frame);
  let name = named;
  return {
    first,
    calls: {
      ...calls,
      whole: async () => {
        const { org, actor, frame } = reader();
        // where the log stands is asked first, so that what is written while the rest is read is read again
        const place = await calls.place();
        if (isRefused(place)) {
          return { kind: "refused", refused: place };
        }
        const card = await answered(inTime(cards.read(credentials, { org, card: key })));
        if (isRefused(card)) {
          return { kind: "refused", refused: card };
        }
        if (!card.ok) {
          const refused = written(card);
          return isOfTheCard(refused)
            ? { kind: "read", facts: { ...frame, refused }, place }
            : { kind: "refused", refused };
        }
        const read = await answered(readPiece(credentials, { org, actor }, card.result));
        if (isRefused(read)) {
          return { kind: "refused", refused: read };
        }
        const waiting = asksOf(read);
        const opened = openedAt(waiting, name);
        name = opened?.ask;
        const ask = opened ?? waiting[0];
        const piece = pieceFrom(read, { asks: waiting[0], opened });
        const facts = { ...frame, piece, may: mayOf(read.card, ask), acts: acting(read, ask) };
        return { kind: "read", facts, place };
      },
      looksAgain: () => {
        // the page keeps nothing of what it read last
      },
    },
  };
}
