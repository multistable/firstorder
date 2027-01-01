// SPDX-License-Identifier: Apache-2.0
// The port of a piece as its adapter reads it, from a server that answers in the test, with no browser.
import type { CardView } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";

import { type At, pieceOf } from "../../src/pages/piece/adapter/adapter.ts";
import type { PiecePort } from "../../src/pages/piece/port.ts";
import { type Send, sender } from "../../src/shell/calls.ts";
import { type Asked, lacking, reading } from "./card.ts";
import { serve } from "./serve.ts";

/** A server that no test reaches. */
export const CREDENTIALS = { url: "http://127.0.0.1:1" };

/** The piece that the tests read, and when. */
export const AT: At = { org: "quillmoor", piece: "PLT-28", now: "2026-12-10T14:20:00Z" };

/** The card was not drawn, where the test reads its port. */
class NotDrawn extends Error {}

/** What a test gives a reading beside the card and its lines: what `reading` takes, the page's sender, where it has one, what its reader may do, where that is not all, and the ask that it is opened at. */
type Given = NonNullable<Parameters<typeof reading>[2]> & {
  readonly send?: Send;
  readonly may?: Parameters<typeof lacking>[0];
  readonly ask?: string;
};

/** Reads a card with its lines, and returns its port and what was asked. */
export async function read(
  card: CardView,
  lines: readonly FeedItem[],
  { send = sender(), may = {}, ask, ...given }: Given = {},
): Promise<{ port: PiecePort; asked: Asked[] }> {
  const asked = serve(reading(card, lines, given));
  const piece = await pieceOf(CREDENTIALS, { ...AT, ask }, send, lacking(may));
  if (piece.kind !== "drawn") {
    throw new NotDrawn(piece.kind);
  }
  return { port: piece.port, asked };
}
