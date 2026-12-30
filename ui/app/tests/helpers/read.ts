// SPDX-License-Identifier: Apache-2.0
// The port of a piece as its adapter reads it, from a server that answers in the test, with no browser.
import type { CardView } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";

import { type At, pieceOf } from "../../src/pages/piece/adapter/adapter.ts";
import type { PiecePort } from "../../src/pages/piece/port.ts";
import { type Asked, lacking, reading } from "./card.ts";
import { serve } from "./serve.ts";

/** A server that no test reaches. */
export const CREDENTIALS = { url: "http://127.0.0.1:1" };

/** The piece that the tests read, and when. */
export const AT: At = { org: "quillmoor", piece: "PLT-28", now: "2026-12-10T14:20:00Z" };

/** The card was not drawn, where the test reads its port. */
class NotDrawn extends Error {}

/** Reads a card with its lines, and returns its port, what was asked, and the lacking acts that were called. */
export async function read(
  card: CardView,
  lines: readonly FeedItem[],
  given: Parameters<typeof reading>[2] = {},
): Promise<{ port: PiecePort; asked: Asked[]; called: string[] }> {
  const asked = serve(reading(card, lines, given));
  const called: string[] = [];
  const piece = await pieceOf(CREDENTIALS, AT, lacking(called));
  if (piece.kind !== "drawn") {
    throw new NotDrawn(piece.kind);
  }
  return { port: piece.port, asked, called };
}
