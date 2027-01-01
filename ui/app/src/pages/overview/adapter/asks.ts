// SPDX-License-Identifier: Apache-2.0
// What waits for the reader of Overview, from what the server's list says of it; and what they do about it,
// each act by one command to the card that the ask stands on.
import * as cards from "firstorder/api/cards";
import { ASK_KIND_VALUES, type ListedAsk, type Waiting } from "firstorder/contracts/asks-page";
import type { Check, KnownCheckState, KnownSubject } from "firstorder/contracts/commands";
import type { Credentials } from "firstorder/send";

import { actsOn, type CardActs, optionsOf, type Send, type To } from "../../../shell/calls.ts";
import type { Done } from "../../../shell/port.ts";
import type { Acts, Asked, Wants } from "../port.ts";
import type { Lacking } from "./lacking.ts";
import type { DayRead } from "./read.ts";

/**
 * Returns what an ask wants of the reader, or nothing where no signed board of the page draws it: a trial;
 * a kind that the contract does not know; an ask whose words are left out, and its kind with them; and a
 * question that offers no answer, which words of the reader's own would answer. An agent's words that
 * are held want nothing either, though a board draws them, since no command passes them on.
 */
function wantsOf(ask: ListedAsk): Wants | undefined {
  switch (ASK_KIND_VALUES.find((known) => known === ask.kind)) {
    case "question":
      return ask.options.length === 0 ? undefined : { kind: "question", options: optionsOf(ask) };
    case "acceptance":
      return { kind: "acceptance" };
    case "signoff":
      return { kind: "sign-off" };
    case "trial":
    case "held":
    case undefined:
      return undefined;
  }
}

/** Returns the page's name for an ask: the number of the line that put it, which no other ask of the list has. Its id is one on its card alone, so that two cards may hold asks of one id. */
function nameOf({ line }: ListedAsk): string {
  return String(line);
}

/** Returns what waits for the reader as the page draws it, or nothing where no signed board does. An ask that the server says it cannot read, and whatever else a newer one may say waits, is none that a board draws. */
export function askedOf({ ask }: Waiting, pieceAt: Lacking["pieceAt"]): Asked | undefined {
  const wants = ask === undefined ? undefined : wantsOf(ask);
  if (ask?.question === undefined || wants === undefined) {
    return undefined;
  }
  const { key, title, board } = ask.card;
  return {
    ask: nameOf(ask),
    project: board,
    thing: { kind: "piece", key, title, href: pieceAt(key) },
    wants,
    asked: ask.asked,
    says: ask.question,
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
  /** Its card, as the page read it. */
  readonly to: To;
  /** The revision by which its card's brief is accepted, where that is what it asks for. */
  readonly brief: number | undefined;
  /** The acts that more than one page takes, on its card. */
  readonly on: CardActs;
}

/** What an act ends as where the page has no ask of that name, or none that takes the act: a fault of the code's, which is told to who pressed as any other is, and sends nothing. */
function untaken(): Done {
  return Promise.resolve({ message: "No ask of this page takes that act, so nothing was sent." });
}

/** Returns the acts on the asks of a day as it was read, each sent by the page's one sender to the card of its ask, which is found by the page's name for the ask. */
export function actsOf(
  credentials: Credentials,
  org: string,
  { waiting }: DayRead,
  send: Send,
  { raise, passOn }: Lacking,
): Acts {
  const asks = new Map<string, Named>();
  for (const { ask, brief } of waiting) {
    if (ask !== undefined) {
      const to = { org, card: ask.card.id, revision: ask.card.revision };
      asks.set(nameOf(ask), { ask, to, brief, on: actsOn(credentials, to, send) });
    }
  }
  const by = (name: string, act: (named: Named) => Done): Done => {
    const named = asks.get(name);
    return named === undefined ? untaken() : act(named);
  };
  return {
    // It names the card's revision as it was read, so that nobody signs off what they did not see: the
    // server refuses it `stale` after any later line about the card, a comment or an act of the reader's
    // own too, and they look again. A sign-off that is pinned to the patches that were seen takes its
    // place, once landing builds one.
    signOff: (name) =>
      by(name, ({ ask: { card }, to }) =>
        send("sign off", to, { ...SIGNED_OFF, expect: card.revision }, (at, { expect, ...check }) =>
          cards.check(credentials, { ...at, expect }, check),
        ),
      ),
    accept: (name) =>
      by(name, ({ brief, on }) => (brief === undefined ? untaken() : on.accept(brief))),
    takeOver: (name) => by(name, ({ on }) => on.takeOver()),
    answer: (name, option) => by(name, ({ ask: { ask }, on }) => on.answer(ask, option)),
    raise,
    passOn,
  };
}
