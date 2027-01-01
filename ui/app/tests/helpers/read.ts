// SPDX-License-Identifier: Apache-2.0
// The port of a piece as its adapter reads it, from a server that answers in the test, with no browser.
import type { CardView } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";
import { vi } from "vitest";

import { actsOf } from "../../src/pages/piece/adapter/acts.ts";
import { pieceOf } from "../../src/pages/piece/adapter/adapter.ts";
import type { Acts, PiecePort } from "../../src/pages/piece/port.ts";
import { type Send, sender } from "../../src/shell/calls.ts";
import { type Asked, type Beside, CALLER, EVERYTHING, reading } from "./card.ts";
import { serve } from "./serve.ts";

/** A server that no test reaches. */
export const CREDENTIALS = { url: "http://127.0.0.1:1" };

/** When the tests read a piece. */
const NOW = "2026-12-10T14:20:00Z";

/** The card was not drawn, where the test reads its port. */
class NotDrawn extends Error {}

/** What a test gives a reading beside the card and its lines: what the server says beside them, the page's sender, where it has one, what its reader may do, where that is not all, and the ask that it is opened at. */
interface Given extends Beside {
  readonly send?: Send;
  readonly may?: {
    readonly role?: string;
    readonly holds?: readonly string[];
    readonly answers?: readonly string[];
  };
  readonly ask?: string;
}

/** The port of a page that takes each act, as the app gives none of them yet. */
type Acting = PiecePort & { readonly acts: Acts };

/** Reads a card with its lines, as a page that takes each act does, and returns its port and what was asked. */
export async function read(
  card: CardView,
  lines: readonly FeedItem[],
  { send = sender(), may, ask, ...given }: Given = {},
): Promise<{ port: Acting; asked: Asked[] }> {
  const { role = "member", holds = EVERYTHING.holds, answers = EVERYTHING.answers } = may ?? {};
  const mays = { may: { role, holds: [...holds], answers: [...answers] } };
  const asked = serve(reading(may === undefined ? card : { ...card, ...mays }, lines, given));
  const { zone } = (given.caller ?? CALLER).organisation;
  const taken: Acts[] = [];
  const leave = vi.fn<() => void>();
  const { calls } = pieceOf(CREDENTIALS, { piece: "PLT-28", ask }, leave, (was, drawn) => {
    const acts = actsOf(CREDENTIALS, { org: "quillmoor", now: NOW, zone, ask: drawn }, was, send);
    taken.push(acts);
    return acts;
  });
  await calls.who();
  const piece = await calls.whole();
  const [acts] = taken;
  if (piece.kind === "refused" || piece.facts.piece === undefined || acts === undefined) {
    throw new NotDrawn(piece.kind);
  }
  return { port: { ...piece.facts, now: NOW, acts }, asked };
}
