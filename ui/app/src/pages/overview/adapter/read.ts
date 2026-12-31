// SPDX-License-Identifier: Apache-2.0
// What Overview's adapter reads of the server, before any of it is a fact of the page's: the asks that wait
// for the reader, to the end of their list, with the brief of each that waits for their yes to one; and how
// many open cards stand in each role, by the server's own counts.
import * as asks from "firstorder/api/asks";
import * as cards from "firstorder/api/cards";
import type { KnownAskKind, Waiting } from "firstorder/contracts/asks-page";
import type { CardsPage } from "firstorder/contracts/cards-page";
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import { revisionOf, written } from "../../../shell/calls.ts";

/** How many open cards of a list stand in each role that one stands in, over all of its pages. */
export type Columns = CardsPage["columns"];

/** What waits for the reader, as the list says it. */
export interface WaitingRead extends Waiting {
  /** The revision by which its card's brief is accepted. Absent from all but an ask to accept one. */
  readonly brief?: number;
}

/** What was read of a day. */
export interface DayRead {
  /** What waits for the reader, the one put first first. */
  readonly waiting: readonly WaitingRead[];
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

/** Reads the brief that something waits for the reader's yes to, and returns what waits with the brief's revision, or the refusal of its card; or what waits as it is, where it waits for no such yes. The list of the asks tells of the card's own revision, and of no brief. */
async function withBrief(
  credentials: Credentials,
  org: string,
  one: Waiting,
): Promise<WaitingRead | RefusalDrawn> {
  if (one.ask?.kind !== ("acceptance" satisfies KnownAskKind)) {
    return one;
  }
  const card = await cards.read(credentials, { org, card: one.ask.card.id });
  return card.ok ? { ...one, brief: revisionOf(card.result) } : written(card);
}

/** Returns whether what a call gave is its refusal. */
function isRefused(given: object): given is RefusalDrawn {
  return "message" in given;
}

/** Returns what each of some calls gave, in their order, or the refusal of the first of them that was refused. */
function allOf<Given extends object>(
  given: readonly (Given | RefusalDrawn)[],
): Given[] | RefusalDrawn {
  const read: Given[] = [];
  for (const one of given) {
    if (isRefused(one)) {
      return one;
    }
    read.push(one);
  }
  return read;
}

/**
 * Reads a day: what waits for the reader, and the counts of the open cards, over every board and of each of
 * `boards`; or gives the refusal of what was refused first, in that order, and of a brief after them. The
 * server leaves out of every count a card that the reader may not read, and one on a board that the policy
 * hides out of the count over every board. It fails with the client's `Unanswered` where a call has no answer.
 */
export async function readDay(
  credentials: Credentials,
  org: string,
  boards: readonly string[],
): Promise<DayRead | RefusalDrawn> {
  const [listed, columns, ...each] = await Promise.all([
    waitingOf(credentials, org),
    columnsOf(credentials, org),
    ...boards.map((board) => columnsOf(credentials, org, board)),
  ]);
  if (isRefused(listed)) {
    return listed;
  }
  if (isRefused(columns)) {
    return columns;
  }
  const ofBoards = allOf(each);
  if (isRefused(ofBoards)) {
    return ofBoards;
  }
  const waiting = allOf(await Promise.all(listed.map((one) => withBrief(credentials, org, one))));
  return isRefused(waiting) ? waiting : { waiting, columns, ofBoards };
}
