// SPDX-License-Identifier: Apache-2.0
// What waits for the reader of Overview, from what the server's list says of it; and what they do about it,
// each act by one command to the card that the ask stands on.
import * as cards from "firstorder/api/cards";
import { ASK_KIND_VALUES, type ListedAsk, type Waiting } from "firstorder/contracts/asks-page";
import type { Check, KnownCheckState, KnownSubject } from "firstorder/contracts/commands";
import type { Credentials } from "firstorder/send";

import { actsOn, type CardActs, optionsOf, type Send } from "../../../shell/calls.ts";
import type { Acts, Asked, Wants } from "../port.ts";
import type { Lacking } from "./lacking.ts";
import type { DayRead } from "./read.ts";

/**
 * Returns what an ask wants of the reader, or nothing where no signed board of the page draws it: a trial;
 * a kind that the contract does not know; an ask whose words are left out, and its kind with them; and a
 * question that offers no answer, which words of the reader's own would answer.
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
    case undefined:
      return undefined;
  }
}

/** Returns what waits for the reader as the page draws it, or nothing where no signed board does. An ask that the server says it cannot read, and whatever else a newer one may say waits, is none that a board draws. */
export function askedOf({ ask }: Waiting, pieceAt: Lacking["pieceAt"]): Asked | undefined {
  const wants = ask === undefined ? undefined : wantsOf(ask);
  if (ask?.question === undefined || wants === undefined) {
    return undefined;
  }
  const { key, title, board } = ask.card;
  return {
    ask: ask.ask,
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

/** Returns the acts on the asks of a day as it was read, each sent by the page's one sender to the card of its ask. */
export function actsOf(
  credentials: Credentials,
  org: string,
  { waiting, briefs }: DayRead,
  send: Send,
  { raise, passOn }: Lacking,
): Acts {
  const cardOf = new Map(
    waiting.flatMap(({ ask }) => (ask === undefined ? [] : [[ask.ask, ask.card.id] as const])),
  );
  // the page takes an act on no ask but one that it was given, each of which is there
  const to = (ask: string): { org: string; card: string } => ({ org, card: cardOf.get(ask) ?? "" });
  const on = (ask: string): CardActs => actsOn(credentials, to(ask), send);
  return {
    signOff: (ask) =>
      send("sign off", to(ask), SIGNED_OFF, (at, sent) => cards.check(credentials, at, sent)),
    accept: (ask) => on(ask).accept(briefs.get(to(ask).card) ?? 1),
    takeOver: (ask) => on(ask).takeOver(),
    answer: (ask, option) => on(ask).answer(ask, option),
    raise,
    passOn,
  };
}
