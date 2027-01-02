// SPDX-License-Identifier: Apache-2.0
// What waits for the reader of Overview, from what the server's list says of it; and what they do about it,
// each act by one command to the card that the ask stands on.
import * as cards from "firstorder/api/cards";
import { ASK_KIND_VALUES, type ListedAsk } from "firstorder/contracts/asks-page";
import type { Check, KnownCheckState, KnownSubject } from "firstorder/contracts/commands";
import type { Credentials } from "firstorder/send";

import { actsOn, type CardActs, optionsOf, type Send, type To } from "../../../shell/calls.ts";
import { addressOf } from "../../../shell/link.ts";
import type { Done } from "../../../shell/port.ts";
import type { Acts, Asked, Wants } from "../port.ts";
import type { WaitingRead } from "./read.ts";

/**
 * Returns what an ask wants of the reader. A trial, and a kind that the contract does not know, have no
 * signed board and no act here: each is drawn as a question that offers no answer, so that it is not passed
 * over in silence. So is an acceptance drawn with no answer where no `brief` was read, since the server does not
 * read its card.
 */
function wantsOf(ask: ListedAsk, brief: number | undefined): Wants {
  switch (ASK_KIND_VALUES.find((known) => known === ask.kind)) {
    case "question":
      return { kind: "question", options: optionsOf(ask) };
    case "acceptance":
      return { kind: "acceptance", ...(brief === undefined ? { unread: true } : {}) };
    case "signoff":
      return { kind: "sign-off" };
    case "held":
      return { kind: "held" };
    case "trial":
    case undefined:
      return { kind: "question", options: [] };
  }
}

/** Returns the page's name for an ask: the number of the line that put it, which no other ask of the list has. Its id is one on its card alone, so that two cards may hold asks of one id. */
function nameOf({ line }: ListedAsk): string {
  return String(line);
}

/** Returns what waits for the reader as the page draws it, or nothing where there are no words of it to draw: a private ask that is told without them, one that the server says it cannot read, and whatever else a newer one may say waits. */
export function askedOf({ ask, brief }: WaitingRead): Asked | undefined {
  if (ask?.question === undefined) {
    return undefined;
  }
  const { id, key, title, board } = ask.card;
  return {
    ask: nameOf(ask),
    card: id,
    project: board,
    thing: { kind: "piece", key, title, href: addressOf("/pieces/:piece", { piece: key }) },
    wants: wantsOf(ask, brief),
    asked: ask.asked,
    says: ask.question,
  };
}

/** What the reader was asked about as a row of theirs came: the revision of its card, and that of the card's brief where one was read. */
interface AskedAt {
  readonly card: string;
  readonly revision: number;
  readonly brief: number | undefined;
}

/** Something that waits, as it was last read, with what the reader was asked about, where it is an ask. */
export interface RowRead {
  readonly waits: WaitingRead;
  readonly at: AskedAt | undefined;
}

/**
 * Keeps what the reader was asked about in each row of a page, for as long as the page is theirs: a yes is to
 * what stood there as they were asked. A page that is read again by itself draws the same row, whatever was
 * written about its card meanwhile, so a yes that took up the revision of the last reading would be to what they
 * never saw. The row takes another in two cases alone. Where the reader asked to read it again, it takes what the
 * reading after that gives. Where an act of their own on its card was written, it takes the revision that this
 * left the card at, and no later one.
 */
export class Rows {
  #rows: ReadonlyMap<string, AskedAt> = new Map();
  /** The rows that the reader asked to read again, whose reading is still to come. */
  readonly #again = new Set<string>();

  /** Is told that the reader asked to read a row again. */
  readonly looksAgain = (name: string): void => {
    this.#again.add(name);
  };

  /** Is told of the revision that an act of the reader's own left a card at. */
  readonly wrote = (card: string, revision: number): void => {
    this.#rows = new Map(
      [...this.#rows].map(([name, at]) => [
        name,
        at.card === card ? { ...at, revision: Math.max(at.revision, revision) } : at,
      ]),
    );
  };

  /** Begins a reading, and returns what takes what waits once it was read, and gives each with what the reader was asked about. A row that they ask to read again after the reading began is left for the next. */
  readonly reading = (): ((waiting: readonly WaitingRead[]) => readonly RowRead[]) => {
    const again = new Set(this.#again);
    return (waiting) => {
      const rows = new Map<string, AskedAt>();
      const read = waiting.map((waits): RowRead => {
        const { ask, brief } = waits;
        if (ask === undefined) {
          return { waits, at: undefined };
        }
        const name = nameOf(ask);
        const { id: card, revision } = ask.card;
        const before = again.has(name) ? undefined : this.#rows.get(name);
        const at = { card, revision, ...before, brief: before?.brief ?? brief };
        rows.set(name, at);
        return { waits, at };
      });
      this.#rows = rows;
      for (const name of again) {
        this.#again.delete(name);
      }
      return read;
    };
  };
}

/** What signs off a card's change: its check of this name, which is what a landing reads. */
const SIGNED_OFF = {
  check: "signoff",
  subject: "card" satisfies KnownSubject,
  state: "passed" satisfies KnownCheckState,
} satisfies Check;

/** What an act on an ask is sent by, all of it of the one ask that the page named. */
interface Named {
  readonly ask: ListedAsk;
  /** Its card, as it was last read. */
  readonly to: To;
  readonly at: AskedAt;
  /** The acts that more than one page takes, on its card. */
  readonly on: CardActs;
}

/** What an act ends as where the page has no ask of that name, or none that takes the act: a fault of the code's, which is told to who pressed as any other is, and sends nothing. */
function untaken(): Done {
  return Promise.resolve({ message: "No ask of this page takes that act, so nothing was sent." });
}

/** Returns the acts on what waits as it was read, each sent by the page's one sender to the card of its ask, which is found by the page's name for the ask. No command raises a budget, and this page has no press yet that passes an agent's held words on, so there is no act that does either. */
export function actsOf(
  credentials: Credentials,
  org: string,
  rows: readonly RowRead[],
  send: Send,
): Acts {
  const asks = new Map<string, Named>();
  for (const { waits, at } of rows) {
    const { ask } = waits;
    if (ask !== undefined && at !== undefined) {
      const to = { org, card: ask.card.id, revision: ask.card.revision };
      asks.set(nameOf(ask), { ask, to, at, on: actsOn(credentials, to, send) });
    }
  }
  const by = (name: string, act: (named: Named) => Done): Done => {
    const named = asks.get(name);
    return named === undefined ? untaken() : act(named);
  };
  return {
    // It names the card's revision as the reader was asked, so that nobody signs off what they did not see:
    // the server refuses it `stale` after any later line about the card that is not of an act of their own, a
    // comment too, and they look again. A sign-off that is pinned to the patches that were seen takes its
    // place, once landing builds one.
    signOff: (name) =>
      by(name, ({ to, at: { revision } }) =>
        send("sign off", to, { ...SIGNED_OFF, expect: revision }, (at, { expect, ...check }) =>
          cards.check(credentials, { ...at, expect }, check),
        ),
      ),
    // It names the brief's revision in the same way, and is refused once the brief was written anew.
    accept: (name) =>
      by(name, ({ at: { brief }, on }) => (brief === undefined ? untaken() : on.accept(brief))),
    takeOver: (name) => by(name, ({ on }) => on.takeOver()),
    answer: (name, option) => by(name, ({ ask: { ask }, on }) => on.answer(ask, option)),
  };
}
