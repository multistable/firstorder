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
import type { WaitingRead } from "./read.ts";

/**
 * Returns what an ask wants of the reader. A trial, and a kind that the contract does not know, have no
 * signed board and no act here: each is drawn as a question that offers no answer, so that it is not passed
 * over in silence.
 */
function wantsOf(ask: ListedAsk): Wants {
  switch (ASK_KIND_VALUES.find((known) => known === ask.kind)) {
    case "question":
      return { kind: "question", options: optionsOf(ask) };
    case "acceptance":
      return { kind: "acceptance" };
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

/** Returns what waits for the reader as the page draws it, or nothing where there are no words of it to draw: a private ask that is told without them, one that the server says it cannot read, and whatever else a newer one may say waits. The page of a piece is not built, so its thing has no address. */
export function askedOf({ ask }: Waiting): Asked | undefined {
  if (ask?.question === undefined) {
    return undefined;
  }
  const { id, key, title, board } = ask.card;
  return {
    ask: nameOf(ask),
    card: id,
    project: board,
    thing: { kind: "piece", key, title },
    wants: wantsOf(ask),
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

/** Returns the acts on what waits as it was read, each sent by the page's one sender to the card of its ask, which is found by the page's name for the ask. No command raises a budget or passes on an agent's words, so there is no act that does. */
export function actsOf(
  credentials: Credentials,
  org: string,
  waiting: readonly WaitingRead[],
  send: Send,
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
  };
}
