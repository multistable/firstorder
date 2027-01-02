// SPDX-License-Identifier: Apache-2.0
// The pages that are kept right, as their adapters open and read them, from a server that answers in the test,
// with no browser.
import type { CardView } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";
import { vi } from "vitest";

import { overviewOf } from "../../src/pages/overview/adapter/adapter.ts";
import type { Sent } from "../../src/pages/piece/adapter/acts.ts";
import { pieceOf } from "../../src/pages/piece/adapter/adapter.ts";
import type { PiecePort } from "../../src/pages/piece/port.ts";
import { type Send, sender } from "../../src/shell/server/calls.ts";
import { type Asked, type Beside, EVERYTHING, reading } from "./card.ts";
import { serve } from "./serve.ts";

/** A server that no test reaches. */
export const CREDENTIALS = { url: "http://127.0.0.1:1" };

/** What is called once the reader of a page is signed in no more. */
type Leave = (organisation: string | undefined) => void;

/** Opens Overview for one reader, of whom nothing was read yet, with the page's sender. */
export function opensOverview(
  send: Send = sender(),
  leave: Leave = vi.fn<Leave>(),
): ReturnType<typeof overviewOf> {
  return overviewOf(CREDENTIALS, send, leave);
}

/** Opens the page of the piece that the tests read in the same way, at an ask where one is named, with these acts beside those that the piece takes. */
export function opensPiece(
  ask?: string,
  send: Send = sender(),
  also?: readonly Sent[],
): ReturnType<typeof pieceOf> {
  return pieceOf(CREDENTIALS, { piece: "PLT-28", ask }, send, vi.fn<Leave>(), also);
}

/** When the tests read a piece. */
const NOW = "2026-12-10T14:20:00Z";

/** The card was not drawn, where the test reads its port. */
class NotDrawn extends Error {}

/** What a test gives a reading beside the card and its lines: what the server says beside them, the page's sender, where it has one, what its reader may do, where that is not all, the ask that it is opened at, and the acts that the page is given beside those that the piece takes: the answers of an ask, where it says none. */
interface Given extends Beside {
  readonly send?: Send;
  readonly may?: {
    readonly role?: string;
    readonly holds?: readonly string[];
    readonly answers?: readonly string[];
  };
  readonly ask?: string;
  readonly also?: readonly Sent[];
}

/** What answers an ask of a piece, which the app gives the page none of yet. */
const ANSWERS: readonly Sent[] = ["answer", "accept", "askForChanges"];

/** Reads a card with its lines, as a page does that takes the answers of an ask too, and where it is given none of them as the app's, and returns its port and what was asked. */
export async function read(
  card: CardView,
  lines: readonly FeedItem[],
  { send = sender(), may, ask, also = ANSWERS, ...given }: Given = {},
): Promise<{ port: PiecePort; asked: Asked[] }> {
  const { role = "member", holds = EVERYTHING.holds, answers = EVERYTHING.answers } = may ?? {};
  const mays = { may: { role, holds: [...holds], answers: [...answers] } };
  const asked = serve(reading(may === undefined ? card : { ...card, ...mays }, lines, given));
  const { calls } = opensPiece(ask, send, also);
  await calls.who();
  const piece = await calls.whole();
  if (piece.kind === "refused" || piece.facts.piece === undefined) {
    throw new NotDrawn(piece.kind);
  }
  return { port: { ...piece.facts, now: NOW }, asked };
}
