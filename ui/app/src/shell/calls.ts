// SPDX-License-Identifier: Apache-2.0
// What the adapter of every page calls the server with, by the TypeScript client: the lines about a card,
// what a reading gives, what a refusal and a fault become, the sender of the page's commands, and what more
// than one page reads of an ask or sends about a card.
import * as cards from "firstorder/api/cards";
import * as feed from "firstorder/api/feed";
import type { AskPut, CardView } from "firstorder/contracts/card-view";
import type { Answered, Committed, Refused } from "firstorder/contracts/committed";
import type { FeedItem } from "firstorder/contracts/feed";
import type { Refusal } from "firstorder/contracts/refusal";
import { type Credentials, Unanswered } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import type { Done, Option } from "./port.ts";

/** What a reading gives: the page's port, the refusal of a call, or that what was read stands in a way that no signed board draws, or that boards draw and no endpoint answers whole yet. */
export type Reading<Port> =
  | { readonly kind: "drawn"; readonly port: Port }
  | { readonly kind: "refused"; readonly refused: RefusalDrawn }
  | { readonly kind: "undrawn" };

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

/** Reads the feed a page at a time, every line of it or those about one card, to the first line that is `enough`, with it, or to the last; or gives the refusal of the page that was refused. */
async function linesUntil(
  enough: (line: FeedItem) => boolean,
  credentials: Credentials,
  at: { readonly org: string; readonly ofCard?: string },
): Promise<FeedItem[] | RefusalDrawn> {
  const lines: FeedItem[] = [];
  let after: number | undefined;
  for (;;) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a page says where the next one begins
    const page = await feed.read(credentials, { ...at, ...(after === undefined ? {} : { after }) });
    if ("ok" in page) {
      return written(page);
    }
    let why = "";
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    for await (const { item, end } of page) {
      if (item !== undefined) {
        lines.push(item);
        if (enough(item)) {
          return lines;
        }
      }
      why = end?.why ?? why;
      after = end?.after ?? after;
    }
    if (why !== "limit") {
      return lines;
    }
  }
}

/** Reads every line about a card, or gives the refusal of the page that was refused. */
export function linesOf(
  credentials: Credentials,
  org: string,
  card: string,
): Promise<FeedItem[] | RefusalDrawn> {
  return linesUntil(() => false, credentials, { org, ofCard: card });
}

/** Returns whether a line of the feed is about a card. The others are the organisation's own, as that of its making. */
function isWork({ card }: FeedItem): boolean {
  return card !== undefined;
}

/** Reads the feed to its first line about a card, and returns whether it has one that its reader may read; or gives the refusal of the page that was refused. */
export async function anyWork(
  credentials: Credentials,
  org: string,
): Promise<boolean | RefusalDrawn> {
  const lines = await linesUntil(isWork, credentials, { org });
  return Array.isArray(lines) ? lines.some((line) => isWork(line)) : lines;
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
 * somebody undid meanwhile, and the server judges it as the card then stands. A command that is the same
 * one at `any` revision is a comment: its key is its id, and the card's own agent moves the revision.
 */
export interface To extends At {
  readonly revision: number | "any";
}

/**
 * Sends a command to a card, under a key made for it. The command's name, the card, its revision and every
 * argument that is `sent` tell it from another, so `call` makes the client's call with these, but for the
 * revision, and with nothing else but the key.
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
    try {
      const { org, card, revision } = to;
      const says = JSON.stringify([command, org, card, revision, sent]);
      const key = kept.get(says) ?? keyed();
      kept.set(says, key);
      const answer = await call({ org, card, key }, sent);
      if (answer.ok || !answer.error.retryable) {
        kept.delete(says);
      }
      if (!answer.ok) {
        return written(answer);
      }
      await shows?.(lastOf(answer.result));
      return "done";
    } catch (error) {
      return { message: error instanceof Error ? error.message : String(error) };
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
  /** Accepts the card's brief at a revision, as `revisionOf` says it. */
  readonly accept: (brief_revision: number) => Done;
  readonly takeOver: () => Done;
}

/** Returns those acts on one card, each sent by the page's one sender. */
export function actsOn(credentials: Credentials, to: To, send: Send): CardActs {
  return {
    answer: (ask, option) =>
      send("answer", to, { ask, option }, (at, sent) => cards.answer(credentials, at, sent)),
    accept: (brief_revision) =>
      send("accept", to, { brief_revision }, (at, sent) => cards.accept(credentials, at, sent)),
    takeOver: () => send("take", to, {}, (at, sent) => cards.take(credentials, at, sent)),
  };
}
