// SPDX-License-Identifier: Apache-2.0
// What the adapter of every page calls the server with, by the TypeScript client: the lines about a card,
// what a refusal and a fault become, the sender of the page's commands, and what more than one page reads of
// an ask or sends about a card.
import * as cards from "firstorder/api/cards";
import * as feed from "firstorder/api/feed";
import type { AskPut, CardView } from "firstorder/contracts/card-view";
import type { Answered, Committed, Refused } from "firstorder/contracts/committed";
import type { FeedItem, NamedActor } from "firstorder/contracts/feed";
import type { Refusal } from "firstorder/contracts/refusal";
import { type Credentials, Unanswered } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import type { Done, Option } from "../port.ts";

/** Returns a detail of a refusal in one line: a text as it is, several things one after the other, and anything else as JSON. */
function lined(detail: unknown): string {
  if (Array.isArray(detail)) {
    return detail.map((one: unknown) => lined(one)).join(", ");
  }
  return typeof detail === "string" ? detail : JSON.stringify(detail);
}

/**
 * Returns a refusal of the server's as a page shows it, with not a word changed. What the server says to do
 * about it is left out: it speaks to a program, of keys and of revisions, and a page's reader has neither.
 */
export function written({ error }: { readonly error: Refusal }): RefusalDrawn {
  const { code, class: kind, message, retryable, details } = error;
  return {
    message,
    code,
    retryable,
    ...(kind === undefined ? {} : { class: kind }),
    ...(details === undefined
      ? {}
      : {
          details: Object.fromEntries(
            Object.entries(details).map(([name, detail]) => [name, lined(detail)]),
          ),
        }),
  };
}

/** How long a call of a reading may take before it counts as one that nothing answered: a connection that is gone may say nothing for minutes. */
export const PATIENCE = 30_000;

/**
 * Returns what a call gives, or fails once it took too long, as a call that nothing answered does. The time is
 * that of one call, so that a server that is slow and answers each is read to the end; and the reading that
 * made a call which is given up ends there, so that it asks nothing more beside the next. What the call gives
 * after that is dropped.
 */
export async function inTime<Given>(call: Promise<Given>): Promise<Given> {
  const late = Promise.withResolvers<never>();
  const timer = setTimeout(() => {
    late.reject(new Unanswered("Nothing answered in time."));
  }, PATIENCE);
  try {
    return await Promise.race([call, late.promise]);
  } finally {
    clearTimeout(timer);
  }
}

/** Returns what a call gives, or its refusal where nothing answered it. */
export async function answered<Given>(call: Promise<Given>): Promise<Given | RefusalDrawn> {
  try {
    return await call;
  } catch (error) {
    return unanswered(error);
  }
}

/** Returns whether what a call gave is its refusal. */
export function isRefused(given: unknown): given is RefusalDrawn {
  return typeof given === "object" && given !== null && "message" in given;
}

/** A page of one of the server's lists, and what the next one begins after, where another stands after it. */
interface ListPage {
  readonly items: readonly unknown[];
  readonly after?: string;
}

/** Reads a list to its end, a page at a time, each after where the one before it ended; and gives all that its pages hold, with the first of them. Or it gives the refusal of the page that was refused. */
export async function everyPage<Page extends ListPage>(
  list: (
    after: string | undefined,
  ) => Promise<{ readonly ok: true; readonly result: Page } | Refused>,
): Promise<
  { readonly items: readonly Page["items"][number][]; readonly first: Page } | RefusalDrawn
> {
  const items: Page["items"][number][] = [];
  let first: Page | undefined;
  let after: string | undefined;
  for (;;) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a page says where the next one begins
    const page = await inTime(list(after));
    if (!page.ok) {
      return written(page);
    }
    first ??= page.result;
    items.push(...page.result.items);
    ({ after } = page.result);
    if (after === undefined) {
      return { items, first };
    }
  }
}

/** The refusals that are of whoever reads, whichever call they answer. */
const OF_THE_READER = new Set<string | undefined>(["not_signed_in", "no_organisation"]);

/** Returns whether a refusal is of the one card that was asked for, as of one that a newer server wrote: not where the server is away for now, or the reader is signed in there no more. */
export function isOfTheCard({ retryable, code }: RefusalDrawn): boolean {
  return retryable !== true && !OF_THE_READER.has(code);
}

/** Reads one thing that holds up nothing else of its page: gives it, or nothing where the server refuses that thing alone; or gives a refusal of any other sort. */
export async function alone<Result>(
  call: Promise<{ readonly ok: true; readonly result: Result } | Refused>,
): Promise<{ readonly read?: Result } | RefusalDrawn> {
  const answer = await inTime(call);
  if (answer.ok) {
    return { read: answer.result };
  }
  const refused = written(answer);
  return isOfTheCard(refused) ? {} : refused;
}

/** Where in the feed a page of it is read, and whether it is the lines about one card or every line. */
interface FeedAt {
  readonly org: string;
  readonly ofCard?: string;
  readonly after: number | undefined;
}

/** A page of the feed, as far as it was read. */
interface FeedRead {
  readonly lines: readonly FeedItem[];
  /** Whoever did what the lines say, and has a name. */
  readonly people: readonly NamedActor[];
  /** Whether it was read to a line that is enough, and no further. */
  readonly isEnough: boolean;
  /** Whether another page stands after it, and the line after which that one begins. */
  readonly isMore: boolean;
  readonly after: number | undefined;
}

/** Reads a page of the feed to the first line that is `enough`, with it, or to the page's end; or gives its refusal. */
async function feedPage(
  enough: (line: FeedItem) => boolean,
  credentials: Credentials,
  { after, ...at }: FeedAt,
): Promise<FeedRead | RefusalDrawn> {
  const page = await feed.read(credentials, { ...at, ...(after === undefined ? {} : { after }) });
  if ("ok" in page) {
    return written(page);
  }
  const lines: FeedItem[] = [];
  const people: NamedActor[] = [];
  let [isMore, next] = [false, after];
  for await (const { item, end } of page) {
    if (item !== undefined) {
      lines.push(item);
      if (enough(item)) {
        return { lines, people, isEnough: true, isMore, after: next };
      }
    }
    if (end !== undefined) {
      [isMore, next] = [end.why === "limit", end.after];
      people.push(...(end.people ?? []));
    }
  }
  return { lines, people, isEnough: false, isMore, after: next };
}

/** The lines about a card, the oldest first, with whoever did what they say and has a name. */
export type Lines = Pick<FeedRead, "lines" | "people">;

/** Reads every line about a card, or gives the refusal of the page that was refused. */
export async function linesOf(
  credentials: Credentials,
  org: string,
  card: string,
): Promise<Lines | RefusalDrawn> {
  const lines: FeedItem[] = [];
  const people: NamedActor[] = [];
  let after: number | undefined;
  for (;;) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a page says where the next one begins
    const page = await inTime(feedPage(() => false, credentials, { org, ofCard: card, after }));
    if (isRefused(page)) {
      return page;
    }
    lines.push(...page.lines);
    people.push(...page.people);
    if (!page.isMore) {
      return { lines, people };
    }
    ({ after } = page);
  }
}

/** Returns whether a line of the feed is about a card. The others are the organisation's own, as that of its making. */
function isWork({ card }: FeedItem): boolean {
  return card !== undefined;
}

/**
 * Returns what says whether an organisation never had a card, by the feed as its reader may read it; or gives
 * the refusal of the page that was refused. It is no where a line is about a card, and where the reader may read
 * no line at all: who may read the organisation's making and nothing after it knows that nothing came after it,
 * and who may read nothing knows nothing. A page that was looked through is not read again, so each asking goes
 * on where the last one ended.
 */
export function asksWhetherNew(
  credentials: Credentials,
): (org: string) => Promise<boolean | RefusalDrawn> {
  let after: number | undefined;
  let [wasWork, wasAny] = [false, false];
  return async (org) => {
    let isMore = true;
    while (isMore && !wasWork) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- as above
      const page = await inTime(feedPage(isWork, credentials, { org, after }));
      if (isRefused(page)) {
        return page;
      }
      wasWork = page.isEnough;
      wasAny ||= page.lines.length > 0;
      ({ isMore, after } = page);
    }
    return wasAny && !wasWork;
  };
}

/**
 * Returns a key for a command, which is the id of a comment too: a UUID of version 4. It is made of
 * random bytes, since a browser gives `crypto.randomUUID` to no page that is served over plain http.
 */
function keyed(): string {
  const hex = [...crypto.getRandomValues(new Uint8Array(16))]
    .map((byte) => byte.toString(16).padStart(2, "0"))
    .join("");
  // the 4 says the version, and the 8 the variant, each in its place in every UUID (RFC 9562)
  const parts = [
    hex.slice(0, 8),
    hex.slice(8, 12),
    `4${hex.slice(13, 16)}`,
    `8${hex.slice(17, 20)}`,
  ];
  return [...parts, hex.slice(20)].join("-");
}

/** The card that a command is sent to. */
interface At {
  readonly org: string;
  readonly card: string;
}

/**
 * The card that a command is sent to, as the page read it. A kept key is remembered with the revision,
 * which is not sent: once the card was read at another, the same act is meant anew, as a pause is that
 * somebody undid meanwhile, and the server judges it as the card then stands. A comment's key is its id, and the
 * card's own agent moves the revision: of a comment it is told whether the card `has` one of an id, and its key is
 * kept until it has that, since the same words are another comment then.
 */
export type To = At &
  ({ readonly revision: number } | { readonly has: (comment: string) => boolean });

/**
 * Sends a command to a card, under a key made for it. The command's name, the card, its revision and every
 * argument that is `sent` tell it from another, so `call` makes the client's call with these, but for the
 * revision, and with nothing else but the key. A refusal under which the key is kept says the key.
 */
export type Send = <Sent extends object>(
  command: string,
  to: To,
  sent: Sent,
  call: (at: At & { readonly key: string }, sent: Sent) => Promise<Answered | Refused>,
) => Done;

/**
 * Returns what a reading is refused with where its call has no answer, in the client's own words. Any
 * other fault is thrown on, to whoever mounts the page: it is the code's, and a page that drew it as a
 * refusal would pass it off as the server's. An act does otherwise, as `sender` says.
 */
export function unanswered(error: unknown): RefusalDrawn {
  if (error instanceof Unanswered) {
    return { message: error.message };
  }
  throw error;
}

/** Returns the last line that a command wrote. */
function lastOf({ seqs }: Committed): number {
  return Math.max(0, ...seqs);
}

/**
 * Returns what sends the commands of one page. Whoever mounts the page makes it once, and hands it to each
 * reading: a command that no answer came to, or whose refusal says that it is worth trying again, may have
 * been written all the same, so it keeps its key for as long as the page lives, and the reader who takes
 * the same act again, on the card as it was read, does not take it twice.
 *
 * Whatever goes wrong ends as a refusal, and nothing is thrown: the reader pressed, and is told only by what
 * the act ends as, so that a fault thrown there would reach nobody. A reading does otherwise, as
 * `unanswered` says.
 *
 * A page that is kept right gives what it does once an act is written, `shows`, with the act's last line: it reads
 * again, and the act is done as that ends, so that its mark stands until the page shows what it wrote.
 */
export function sender(shows?: (line: number) => Promise<void>): Send {
  const kept = new Map<string, string>();
  return async (command, to, sent, call) => {
    let key: string | undefined;
    try {
      const { org, card } = to;
      const revision = "revision" in to ? to.revision : undefined;
      const says = JSON.stringify([command, org, card, revision, sent]);
      const before = kept.get(says);
      const isOver = before === undefined || ("has" in to && to.has(before));
      key = isOver ? keyed() : before;
      kept.set(says, key);
      const answer = await call({ org, card, key }, sent);
      if (!answer.ok && answer.error.retryable) {
        return { ...written(answer), key };
      }
      kept.delete(says);
      if (!answer.ok) {
        return written(answer);
      }
      await shows?.(lastOf(answer.result));
      return "done";
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      return key === undefined ? { message } : { message, key };
    }
  };
}

/** Returns the answers that an ask offers, in its own order. */
export function optionsOf({
  options,
  recommend,
}: Pick<AskPut, "options" | "recommend">): readonly Option[] {
  return options.map(({ key, text }) => ({
    option: key,
    says: text,
    recommended: key === recommend,
  }));
}

/** Returns the revision of a card's brief by which a person says yes or no to it. A revision counts from 1, and the server judges a card that has no brief on none. */
export function revisionOf({ brief }: Pick<CardView, "brief">): number {
  return brief?.revision ?? 1;
}

/** The acts on a card that more than one page takes, each by the one command that they all send. */
export interface CardActs {
  readonly answer: (ask: string, option: string) => Done;
  /** Accepts the card's brief at a revision, as `revisionOf` says it; and where the page says at which revision of the card its reader was `shown` that, the server refuses it once anything was written since. */
  readonly accept: (brief_revision: number, shown?: { readonly expect?: number }) => Done;
  readonly takeOver: () => Done;
}

/** Returns those acts on one card, each sent by the page's one sender. */
export function actsOn(credentials: Credentials, to: To, send: Send): CardActs {
  return {
    answer: (ask, option) =>
      send("answer", to, { ask, option }, (at, sent) => cards.answer(credentials, at, sent)),
    accept: (brief_revision, shown = {}) =>
      send("accept", to, { brief_revision, ...shown }, (at) =>
        cards.accept(credentials, { ...at, ...shown }, { brief_revision }),
      ),
    takeOver: () => send("take", to, {}, (at, sent) => cards.take(credentials, at, sent)),
  };
}
