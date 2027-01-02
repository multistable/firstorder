// SPDX-License-Identifier: Apache-2.0
// The adapter of a piece's page: its facts and its acts, by the calls of the TypeScript client, and the calls that
// keep them right. It reads who reads the page, then the card and everything about it. What the server does not say
// or do yet is absent from the port, and the page draws nothing in its place.
import * as cards from "firstorder/api/cards";
import type { Credentials } from "firstorder/send";

import type { Calls, Kept } from "../../../shell/server/again.ts";
import {
  answered,
  inTime,
  isOfTheCard,
  isRefused,
  type Send,
  written,
} from "../../../shell/server/calls.ts";
import { readFor } from "../../../shell/server/reader.ts";
import { Rows } from "../../../shell/server/rows.ts";
import type { NoPiece, PiecePort } from "../port.ts";
import { actsOf } from "./acts.ts";
import { pieceFrom } from "./facts.ts";
import { readPiece } from "./read.ts";

/** The facts of the page: its port, but for what it has of its being read again. */
export type Facts = Omit<PiecePort, keyof Kept> | Omit<NoPiece, keyof Kept>;

/** Which piece a page is of, by its key; and the id of the ask that the page's address names, where it names one. */
export interface At {
  readonly piece: string;
  readonly ask?: string | undefined;
}

/**
 * Returns the facts of the page while nothing at all is read, and the calls that keep it right, all of them of
 * one reader. A refusal of the card alone, as of one that is not there, is a fact of the page, and is drawn as the
 * server wrote it; any other ends the reading, and the page keeps what it has. `send`, the page's one sender, sends
 * its acts. Once nobody is signed in `leave` is called, with the organisation whose page it was, where that was ever
 * known. The ask that the address names is looked for until it is found not to wait for the reader: one that comes to
 * wait for them later comes as any. A yes is to what stood there as its reader was first shown it, which `Rows` keeps.
 */
export function pieceOf(
  credentials: Credentials,
  { piece: key, ask: named }: At,
  send: Send,
  leave: (organisation: string | undefined) => void,
): { readonly first: Facts; readonly calls: Omit<Calls<Facts>, "another"> } {
  const { first, reader, calls } = readFor<Facts>(credentials, leave, (_org, frame) => frame);
  let name = named;
  const rows = new Rows();
  const acting = rows.telling(send);
  return {
    first,
    calls: {
      ...calls,
      whole: async () => {
        const { org, actor, frame } = reader();
        const shown = rows.reading();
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
        const piece = pieceFrom(read, name);
        const { asks, opened } = piece;
        name = opened?.ask;
        const page = { org, zone: frame.zone, ask: opened ?? asks, shown };
        const comments = read.card.comments.map(({ comment }) => comment);
        const facts = { ...frame, piece, comments, ...actsOf(credentials, page, read, acting) };
        return { kind: "read", facts, place };
      },
      looksAgain: rows.looksAgain,
    },
  };
}
