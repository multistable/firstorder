// SPDX-License-Identifier: Apache-2.0
// What Overview's adapter reads of the server, before any of it is a fact of the page's: who reads it; the
// asks that wait for them, to the end of their list, with the brief of each that waits for their yes to one;
// the open cards of each board, as `boards.ts` counts them; and, where there is none of these, whether a card
// is open on no board of theirs, and then whether there ever was one.
import * as asks from "firstorder/api/asks";
import * as caller from "firstorder/api/caller";
import * as cards from "firstorder/api/cards";
import type { KnownAskKind, Waiting } from "firstorder/contracts/asks-page";
import type { CallerView } from "firstorder/contracts/caller";
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import { inTime, revisionOf, written } from "../../../shell/calls.ts";
import { type BoardRead, counted, isAnyAtWork, isAnyOpen, shownBoards } from "./boards.ts";

/** What waits for the reader, as the list says it. */
export interface WaitingRead extends Waiting {
  /** The revision by which its card's brief is accepted. Absent from all but an ask to accept one, and from that too where the server does not read the card. */
  readonly brief?: number;
}

/** What was read of a day. */
export interface DayRead {
  /** What waits for the reader, the one put first first. */
  readonly waiting: readonly WaitingRead[];
  /** Each board that the reader may read, but for one that the policy hides, which is left out of every page that shows the cards of all boards. */
  readonly boards: readonly BoardRead[];
  /** Whether there never was a card, as far as the reader may read: nothing waits for them, none that they may read is open, and the log tells of none. So the page never tells by it that a board closed to them exists. Where the log tells the reader nothing at all, as it tells a guest, it is not said. */
  readonly isNew: boolean;
  /** The number of the log's last line as the first of the asks were read. Everything else was read after it, so that the day holds that line and every one before it. */
  readonly place: number | undefined;
}

/** Returns whether what a call gave is its refusal. */
export function isRefused(given: object): given is RefusalDrawn {
  return "message" in given;
}

/** Reads who reads the page, or gives the refusal. */
export async function readCaller(credentials: Credentials): Promise<CallerView | RefusalDrawn> {
  const answer = await inTime(caller.read(credentials));
  return answer.ok ? answer.result : written(answer);
}

/** Reads the number of the log's last line, by a page of one ask, or gives the refusal. */
export async function readPlace(
  credentials: Credentials,
  org: string,
): Promise<number | undefined | RefusalDrawn> {
  const page = await inTime(asks.list(credentials, { org, limit: 1 }));
  return page.ok ? page.result.place : written(page);
}

/** Reads everything that waits for the reader, a page of its list at a time, with where the log stood as the first was read; or gives the refusal of the page that was refused. */
async function waitingOf(
  credentials: Credentials,
  org: string,
): Promise<
  { readonly waiting: readonly Waiting[]; readonly place: number | undefined } | RefusalDrawn
> {
  const first = await inTime(asks.list(credentials, { org }));
  if (!first.ok) {
    return written(first);
  }
  const waiting = [...first.result.items];
  let { after } = first.result;
  while (after !== undefined) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a page says after which ask the next one begins
    const page = await inTime(asks.list(credentials, { org, afterAsk: after }));
    if (!page.ok) {
      return written(page);
    }
    waiting.push(...page.result.items);
    ({ after } = page.result);
  }
  return { waiting, place: first.result.place };
}

/** The refusals that are of whoever reads, whichever call they answer. */
const OF_THE_READER = new Set<string | undefined>(["not_signed_in", "no_organisation"]);

/** Returns whether a refusal is of the one card that was asked for, as of one that a newer server wrote: not where the server is away for now, or the reader is signed in there no more. */
function isOfTheCard({ retryable, code }: RefusalDrawn): boolean {
  return retryable !== true && !OF_THE_READER.has(code);
}

/**
 * Reads the brief that something waits for the reader's yes to, and returns what waits with the brief's
 * revision; or what waits as it is, where it waits for no such yes, and where the server does not read its card,
 * which holds up nothing else of the day. It gives the refusal of any other sort. The list of the asks tells of
 * the card's own revision, and of no brief.
 */
async function withBrief(
  credentials: Credentials,
  org: string,
  one: Waiting,
): Promise<WaitingRead | RefusalDrawn> {
  if (one.ask?.kind !== ("acceptance" satisfies KnownAskKind)) {
    return one;
  }
  const card = await inTime(cards.read(credentials, { org, card: one.ask.card.id }));
  if (card.ok) {
    return { ...one, brief: revisionOf(card.result) };
  }
  const refused = written(card);
  return isOfTheCard(refused) ? one : refused;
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
 * and no board of theirs has an open card does it ask whether a card is open on any other, and only where none
 * is does it ask by `isNew` whether there ever was one. It fails with the client's `Unanswered` where a call has
 * no answer.
 */
export async function readDay(
  credentials: Credentials,
  org: string,
  isNew: (org: string) => Promise<boolean | RefusalDrawn>,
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
  const day = { waiting, boards: read, isNew: false, place: listed.place };
  if (waiting.length > 0 || read.some(({ columns: open }) => isAnyOpen(open))) {
    return day;
  }
  const isAtWork = await isAnyAtWork(credentials, org);
  if (typeof isAtWork === "object") {
    return isAtWork;
  }
  const isFirst = !isAtWork && (await isNew(org));
  return typeof isFirst === "object" ? isFirst : { ...day, isNew: isFirst };
}
