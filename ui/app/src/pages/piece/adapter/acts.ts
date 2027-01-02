// SPDX-License-Identifier: Apache-2.0
// The acts of a piece's page, each by one command of the TypeScript client's, beside the permission that the command
// asks for; and which of them a piece takes as it stands. Whether its reader holds the permission the card's read says.
import * as cards from "firstorder/api/cards";
import type { KnownStateCode } from "firstorder/contracts/card-why";
import type { KnownClosing } from "firstorder/contracts/commands";
import type { KnownPermission } from "firstorder/contracts/permissions";
import type { Credentials } from "firstorder/send";

import { actsOn, revisionOf, type Send } from "../../../shell/server/calls.ts";
import type { Acts, Asking, PiecePort } from "../port.ts";
import type { PieceRead } from "./read.ts";
import { pausedAs } from "./refused.ts";
import { waitsForYes } from "./standing.ts";

/** The acts that a command is sent for: not the two that the page offers and does not call yet. */
export type Sent = Exclude<keyof Acts, "restart" | "reopen">;

/**
 * Returns the acts that a piece takes as it stands. A closed one takes words; and it is handed back where the server
 * tells it as a person's still, as one that was declined while they held it, since no agent tells whoever asked for it
 * of the no until then. One that waits for a yes ends by a no, which is none of these. Where the server says that a tag
 * holds the piece it is not paused beside that; where it says something else first, as that a person holds it too, the
 * tag is not seen here.
 */
function takenBy({ card, why }: PieceRead): readonly Sent[] {
  if (card.closed !== undefined) {
    return why?.code === ("taken" satisfies KnownStateCode) ? ["handBack", "comment"] : ["comment"];
  }
  const acts: Sent[] = ["actor" in card.holder ? "handBack" : "takeOver", "comment"];
  if (card.paused !== undefined) {
    acts.push("resume");
  } else if (why?.code !== ("held_by_tag" satisfies KnownStateCode)) {
    acts.push("pause");
  }
  if (!waitsForYes(card)) {
    acts.push("close");
  }
  return acts;
}

/** What the acts are sent for: the organisation, and the zone of its instants; and the ask that the page draws. */
interface Page extends Pick<PiecePort, "zone"> {
  readonly org: string;
  readonly ask: Asking | undefined;
}

/** Returns the acts on a card as it was read for a page, each sent by the page's one sender, and whether the reader may take each: those that it takes as it stands, and `also` others, as an answer to its ask, which the app gives the page none of yet, and its tests do. */
export function actsOf(
  credentials: Credentials,
  { org, zone, ask }: Page,
  read: PieceRead,
  send: Send,
  also: readonly Sent[] = [],
): Pick<PiecePort, "acts" | "may"> {
  const { card, names } = read;
  const { role, holds = [], answers = [] } = card.may ?? {};
  const held = (permission: KnownPermission): boolean => holds.includes(permission);
  const isAsked = ask !== undefined && answers.includes(ask.ask);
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
    accept: [held("card.accept") && isAsked, () => accept(revisionOf(card))],
    // no command asks for a brief to be changed: the words are a comment, which its agent reads
    askForChanges: [held("card.comment"), comment],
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
  const given = [...takenBy(read), ...also];
  return {
    acts: Object.fromEntries(given.map((act) => [act, every[act][1]])),
    may: { role, holds: Object.fromEntries(given.map((act) => [act, every[act][0]])) },
  };
}
