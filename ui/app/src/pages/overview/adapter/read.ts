// SPDX-License-Identifier: Apache-2.0
// What Overview's adapter reads of the server, before any of it is a fact of the page's: who reads it; the
// asks that wait for them, to the end of their list, with the brief of each that waits for their yes to one;
// the open cards of each board, as `boards.ts` counts them; and, where there is none of these, whether there
// ever was a card.
import * as asks from "firstorder/api/asks";
import * as caller from "firstorder/api/caller";
import * as cards from "firstorder/api/cards";
import type { KnownAskKind, Waiting } from "firstorder/contracts/asks-page";
import type { CallerView } from "firstorder/contracts/caller";
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import { anyWork, revisionOf, written } from "../../../shell/calls.ts";
import { type BoardRead, counted, shownBoards } from "./boards.ts";

/** What waits for the reader, as the list says it. */
export interface WaitingRead extends Waiting {
  /** The revision by which its card's brief is accepted. Absent from all but an ask to accept one. */
  readonly brief?: number;
}

/** What was read of a day. */
export interface DayRead {
  /** What waits for the reader, the one put first first. */
  readonly waiting: readonly WaitingRead[];
  /** Each board that the reader may read, but for one that the policy hides, which is left out of every page that shows the cards of all boards. */
  readonly boards: readonly BoardRead[];
  /** Whether the reader may read a card of any sort, open or closed, or something waits for them. It is false for a card that they may not read, so that the page never tells by it that a board closed to them exists. */
  readonly everAtWork: boolean;
  /** The number of the log's last line as the first of the asks were read. Everything else was read after it, so that the day holds that line and every one before it. */
  readonly place: number | undefined;
}

/** Returns whether what a call gave is its refusal. */
export function isRefused(given: object): given is RefusalDrawn {
  return "message" in given;
}

/** Reads who reads the page, or gives the refusal. */
export async function readCaller(credentials: Credentials): Promise<CallerView | RefusalDrawn> {
  const answer = await caller.read(credentials);
  return answer.ok ? answer.result : written(answer);
}

/** Reads the number of the log's last line, by a page of one ask, or gives the refusal. */
export async function readPlace(
  credentials: Credentials,
  org: string,
): Promise<number | undefined | RefusalDrawn> {
  const page = await asks.list(credentials, { org, limit: 1 });
  return page.ok ? page.result.place : written(page);
}

/** Reads everything that waits for the reader, a page of its list at a time, with where the log stood as the first was read; or gives the refusal of the page that was refused. */
async function waitingOf(
  credentials: Credentials,
  org: string,
): Promise<
  { readonly waiting: readonly Waiting[]; readonly place: number | undefined } | RefusalDrawn
> {
  const first = await asks.list(credentials, { org });
  if (!first.ok) {
    return written(first);
  }
  const waiting = [...first.result.items];
  let { after } = first.result;
  while (after !== undefined) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a page says after which ask the next one begins
    const page = await asks.list(credentials, { org, afterAsk: after });
    if (!page.ok) {
      return written(page);
    }
    waiting.push(...page.result.items);
    ({ after } = page.result);
  }
  return { waiting, place: first.result.place };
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
 * Reads a day of an organisation: what waits for the reader, and then the open cards of each board; or gives
 * the refusal of what was refused first, in that order, and of a brief after them. Only where nothing waits
 * and no card is open does it ask whether there ever was one. It fails with the client's `Unanswered` where a
 * call has no answer.
 */
export async function readDay(
  credentials: Credentials,
  org: string,
): Promise<DayRead | RefusalDrawn> {
  const listed = await waitingOf(credentials, org);
  if (isRefused(listed)) {
    return listed;
  }
  const shown = await shownBoards(credentials, org);
  if (isRefused(shown)) {
    return shown;
  }
  const [columns, briefs] = await Promise.all([
    Promise.all(shown.map((board) => counted(credentials, org, board))),
    Promise.all(listed.waiting.map((one) => withBrief(credentials, org, one))),
  ]);
  const read = allOf(columns);
  if (isRefused(read)) {
    return read;
  }
  const waiting = allOf(briefs);
  if (isRefused(waiting)) {
    return waiting;
  }
  const isOpen = read.some((board) => board.columns.some((column) => column.cards > 0));
  const everAtWork = isOpen || waiting.length > 0 || (await anyWork(credentials, org));
  return typeof everAtWork === "object"
    ? everAtWork
    : { waiting, boards: read, everAtWork, place: listed.place };
}
