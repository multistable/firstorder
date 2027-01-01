// SPDX-License-Identifier: Apache-2.0
// What the piece's adapter reads of the server, before any of it is a fact of the page's: the card,
// its lines of the feed, and who reads them, with the name and the zone of their organisation.
import * as callers from "firstorder/api/caller";
import * as cards from "firstorder/api/cards";
import type { CallerView } from "firstorder/contracts/caller";
import type { CardView } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import { linesOf, written } from "../../../shell/calls.ts";

/** What was read of a piece. */
export interface PieceRead {
  readonly card: CardView;
  /** Every line about the card that the caller may read, the oldest first. */
  readonly lines: readonly FeedItem[];
  /** Who reads the page, as the server knows them by what signed them in. */
  readonly caller: CallerView;
}

/** Reads a piece by its key, or gives the refusal of what was refused first. It fails with the client's `Unanswered` where a call has no answer. */
export async function readPiece(
  credentials: Credentials,
  org: string,
  key: string,
): Promise<PieceRead | RefusalDrawn> {
  const card = await cards.read(credentials, { org, card: key });
  if (!card.ok) {
    return written(card);
  }
  const [caller, lines] = await Promise.all([
    callers.read(credentials),
    linesOf(credentials, org, card.result.id),
  ]);
  if (!caller.ok) {
    return written(caller);
  }
  return Array.isArray(lines) ? { card: card.result, lines, caller: caller.result } : lines;
}

/** Returns a text of a line's payload, or nothing where it holds none by that name. */
export function textOf({ payload }: FeedItem, name: string): string | undefined {
  const value = payload?.[name];
  return typeof value === "string" ? value : undefined;
}

/** Returns the last line of a kind whose payload holds a text under a name. */
export function lastLine(
  lines: readonly FeedItem[],
  kind: string,
  name: string,
  text: string,
): FeedItem | undefined {
  return lines.findLast((line) => line.kind === kind && textOf(line, name) === text);
}
