// SPDX-License-Identifier: Apache-2.0
// The acts of a piece's page, each by one command of the TypeScript client's, beside the permission that the command
// asks for. Whether its reader holds that the card's read says; and which of them the piece takes, `taken.ts`.
import * as cards from "firstorder/api/cards";
import type { KnownClosing } from "firstorder/contracts/commands";
import type { KnownPermission } from "firstorder/contracts/permissions";
import type { Credentials } from "firstorder/send";

import { actsOn, revisionOf, type Send } from "../../../shell/server/calls.ts";
import type { AskedIn } from "../../../shell/server/rows.ts";
import type { Acts, Asking, PiecePort } from "../port.ts";
import type { PieceRead } from "./read.ts";
import { pausedAs } from "./refused.ts";
import { answersOf, owedTo, type Sent, takenBy, yesOf } from "./taken.ts";

/** What the acts are sent for: the organisation, and the zone of its instants; the ask that the page draws; and what gives, for what its yes is to by this reading and what is owed still, what the reader was first shown. */
interface Page extends Pick<PiecePort, "zone"> {
  readonly org: string;
  readonly ask: Asking | undefined;
  readonly shown: (read: AskedIn, owed: AskedIn) => AskedIn;
}

/** Returns the acts on a card as it was read for a page, each sent by the page's one sender, and whether the reader may take each: those that it takes as it stands, and those that answer its ask; and what the piece is owed still. */
export function actsOf(
  credentials: Credentials,
  { org, zone, ask, shown }: Page,
  read: PieceRead,
  send: Send,
): Pick<PiecePort, "acts" | "may" | "owed"> {
  const { card, names } = read;
  const { role, holds = [], answers = [] } = card.may ?? {};
  const held = (permission: KnownPermission): boolean => holds.includes(permission);
  const isAsked = ask !== undefined && answers.includes(ask.ask);
  const yes = yesOf(read, ask, shown);
  const to = { org, card: card.id, revision: card.revision };
  const { answer, accept, takeOver } = actsOn(credentials, to, send);
  const has = (id: string): boolean => card.comments.some(({ comment: one }) => one === id);
  const comment: Acts["comment"] = (body) =>
    send("comment", { org, card: card.id, has }, { body }, (at, sent) =>
      cards.comment(credentials, at, { comment: at.key, ...sent }),
    );
  const pause: Acts["pause"] = async () =>
    pausedAs(
      await send("pause", to, {}, (at, sent) => cards.pause(credentials, at, sent)),
      { now: new Date().toISOString(), zone },
      names.said,
    );
  const close: Acts["close"] = (why) =>
    send(
      "close",
      to,
      { how: "not_planned" satisfies KnownClosing, ...(why === "" ? {} : { words: why }) },
      (at, sent) => cards.close(credentials, at, sent),
    );
  const every: { readonly [Act in Sent]: readonly [isHeld: boolean, act: Acts[Act]] } = {
    answer: [isAsked, (option) => answer(ask?.ask ?? "", option)],
    accept: [
      held("card.accept") && (isAsked || ask === undefined),
      () => accept(yes?.brief ?? revisionOf(card), { expect: (yes ?? card).revision }),
    ],
    // no command asks for a brief to be changed: the words are a comment, which its agent reads
    askForChanges: [held("card.comment") && ask?.whose === undefined, comment],
    pause: [held("card.pause"), pause],
    resume: [
      held("card.pause"),
      () => send("resume", to, {}, (at, sent) => cards.resume(credentials, at, sent)),
    ],
    takeOver: [held("card.take"), takeOver],
    handBack: [
      held("card.take"),
      () => send("hand back", to, {}, (at, sent) => cards.handBack(credentials, at, sent)),
    ],
    close: [held("card.close"), close],
    comment: [held("card.comment"), comment],
  };
  const given = [...takenBy(read), ...answersOf(read, ask)];
  return {
    acts: Object.fromEntries(given.map((act) => [act, every[act][1]])),
    may: { role, holds: Object.fromEntries(given.map((act) => [act, every[act][0]])) },
    owed: owedTo(read),
  };
}
