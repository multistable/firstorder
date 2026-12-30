// SPDX-License-Identifier: Apache-2.0
// What the piece's adapter reads of the server, before any of it is a fact of the page's: the card,
// its lines of the feed and the organisation's settings.
import * as cards from "firstorder/api/cards";
import * as feed from "firstorder/api/feed";
import * as settings from "firstorder/api/settings";
import type { CardView } from "firstorder/contracts/card-view";
import type { FeedItem, Refused as FeedRefused } from "firstorder/contracts/feed";
import type { Refusal } from "firstorder/contracts/refusal";
import type { SettingsSpec } from "firstorder/contracts/settings";
import type { Credentials } from "firstorder/send";
import type { Refused } from "firstorder-kit/refusal";

/** What was read of a piece. */
export interface PieceRead {
  readonly card: CardView;
  /** Every line about the card that the caller may read, the oldest first. */
  readonly lines: readonly FeedItem[];
  readonly settings: SettingsSpec;
}

/** Returns a refusal of the server's as a page shows it, with not a word changed. */
export function written({
  error,
  fix,
}: {
  readonly error: Refusal;
  readonly fix?: string;
}): Refused {
  const { code, class: kind, message, retryable } = error;
  return {
    message,
    code,
    retryable,
    ...(kind === undefined ? {} : { class: kind }),
    ...(fix === undefined ? {} : { fix }),
  };
}

/** Reads every line about a card, a page of the feed at a time. */
async function linesOf(
  credentials: Credentials,
  org: string,
  card: string,
): Promise<FeedItem[] | FeedRefused> {
  const lines: FeedItem[] = [];
  let after: number | undefined;
  for (;;) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a page says where the next one begins
    const page = await feed.read(credentials, {
      org,
      ofCard: card,
      ...(after === undefined ? {} : { after }),
    });
    if ("ok" in page) {
      return page;
    }
    let why = "";
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    for await (const { item, end } of page) {
      if (item !== undefined) {
        lines.push(item);
      }
      why = end?.why ?? why;
      after = end?.after ?? after;
    }
    if (why !== "limit") {
      return lines;
    }
  }
}

/** Reads a piece by its key, or gives the refusal of what was refused first. It fails with the client's `Unanswered` where a call has no answer. */
export async function readPiece(
  credentials: Credentials,
  org: string,
  key: string,
): Promise<PieceRead | Refused> {
  const card = await cards.read(credentials, { org, card: key });
  if (!card.ok) {
    return written(card);
  }
  const [set, lines] = await Promise.all([
    settings.read(credentials, { org }),
    linesOf(credentials, org, card.result.id),
  ]);
  if (!set.ok) {
    return written(set);
  }
  return "ok" in lines ? written(lines) : { card: card.result, lines, settings: set.result.spec };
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
