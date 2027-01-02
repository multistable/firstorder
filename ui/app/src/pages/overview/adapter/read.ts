// SPDX-License-Identifier: Apache-2.0
// What Overview's adapter reads of the server, before any of it is a fact of the page's: the asks that wait
// for its reader, with the brief of each that waits for their yes to one; the open cards of each board, as
// `boards.ts` counts them; and, where there is none of these, whether a card is open on no board of theirs,
// and then whether there ever was one.
import * as cards from "firstorder/api/cards";
import type { KnownAskKind, Waiting } from "firstorder/contracts/asks-page";
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import {
  inTime,
  isOfTheCard,
  isRefused,
  revisionOf,
  written,
} from "../../../shell/server/calls.ts";
import { waitingOf } from "../../../shell/server/reader.ts";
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
  const listed = await waitingOf(credentials, { org });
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
  if (isRefused(isAtWork)) {
    return isAtWork;
  }
  const isFirst = !isAtWork && (await isNew(org));
  return isRefused(isFirst) ? isFirst : { ...day, isNew: isFirst };
}
