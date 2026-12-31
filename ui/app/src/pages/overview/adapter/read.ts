// SPDX-License-Identifier: Apache-2.0
// What Overview's adapter reads of the server, before any of it is a fact of the page's: the asks that wait
// for the reader, to the end of their list; the brief of each card that waits for their yes; and how many
// open cards stand in each role, by the server's own counts.
import * as asks from "firstorder/api/asks";
import * as cards from "firstorder/api/cards";
import type { Waiting } from "firstorder/contracts/asks-page";
import type { CardsPage } from "firstorder/contracts/cards-page";
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import { revisionOf, written } from "../../../shell/calls.ts";

/** How many open cards of a list stand in each role that one stands in, over all of its pages. */
export type Columns = CardsPage["columns"];

/** What was read of a day. */
export interface DayRead {
  /** What waits for the reader, the one put first first. */
  readonly waiting: readonly Waiting[];
  /** The revision of its brief by which each card that waits for the reader's acceptance is accepted, by the card's id. */
  readonly briefs: ReadonlyMap<string, number>;
  /** The open cards of every board that the policy shows. */
  readonly columns: Columns;
  /** Those of each board that was asked for, in the order of the asking. */
  readonly ofBoards: readonly Columns[];
}

/** Reads everything that waits for the reader, a page of its list at a time, or gives the refusal of the page that was refused. */
async function waitingOf(credentials: Credentials, org: string): Promise<Waiting[] | RefusalDrawn> {
  const waiting: Waiting[] = [];
  let after: string | undefined;
  do {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a page says after which ask the next one begins
    const page = await asks.list(credentials, {
      org,
      ...(after === undefined ? {} : { afterAsk: after }),
    });
    if (!page.ok) {
      return written(page);
    }
    waiting.push(...page.result.items);
    ({ after } = page.result);
  } while (after !== undefined);
  return waiting;
}

/** Reads the counts of the open cards of one board, or of every board that the policy shows, or gives the refusal. They stand beside each page of the list, so that no more than one card is read. */
async function columnsOf(
  credentials: Credentials,
  org: string,
  ofBoard?: string,
): Promise<Columns | RefusalDrawn> {
  const page = await cards.list(credentials, {
    org,
    ...(ofBoard === undefined ? {} : { ofBoard }),
    limit: 1,
  });
  return page.ok ? page.result.columns : written(page);
}

/** Reads the brief's revision of each card that an ask to accept one stands on, by the card's id, or gives the refusal of the first that was refused: the list of the asks tells of the card's own revision, and of no brief. */
async function briefsOf(
  credentials: Credentials,
  org: string,
  waiting: readonly Waiting[],
): Promise<Map<string, number> | RefusalDrawn> {
  const ids = waiting.flatMap(({ ask }) => (ask?.kind === "acceptance" ? [ask.card.id] : []));
  const read = await Promise.all(
    [...new Set(ids)].map((card) => cards.read(credentials, { org, card })),
  );
  const briefs = new Map<string, number>();
  for (const card of read) {
    if (!card.ok) {
      return written(card);
    }
    briefs.set(card.result.id, revisionOf(card.result));
  }
  return briefs;
}

/**
 * Reads a day: what waits for the reader, and the counts of the open cards, over every board and of each of
 * `boards`; or gives the refusal of what was refused first, in that order. The server leaves out of every
 * count a card that the reader may not read, and one on a board that the policy hides out of the count over
 * every board. It fails with the client's `Unanswered` where a call has no answer.
 */
export async function readDay(
  credentials: Credentials,
  org: string,
  boards: readonly string[],
): Promise<DayRead | RefusalDrawn> {
  const [waiting, columns, ...each] = await Promise.all([
    waitingOf(credentials, org),
    columnsOf(credentials, org),
    ...boards.map((board) => columnsOf(credentials, org, board)),
  ]);
  if (!Array.isArray(waiting)) {
    return waiting;
  }
  if (!Array.isArray(columns)) {
    return columns;
  }
  const ofBoards: Columns[] = [];
  for (const one of each) {
    if (!Array.isArray(one)) {
      return one;
    }
    ofBoards.push(one);
  }
  const briefs = await briefsOf(credentials, org, waiting);
  return briefs instanceof Map ? { waiting, briefs, columns, ofBoards } : briefs;
}
