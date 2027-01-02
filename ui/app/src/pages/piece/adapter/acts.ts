// SPDX-License-Identifier: Apache-2.0
// The acts of a piece's page, each by one command of the TypeScript client's. The app gives the page none of
// them yet, and its tests do.
import * as cards from "firstorder/api/cards";
import type { KnownClosing } from "firstorder/contracts/commands";
import type { Credentials } from "firstorder/send";

import { actsOn, revisionOf, type Send } from "../../../shell/server/calls.ts";
import type { Done } from "../../../shell/port.ts";
import type { Acts, Asking, PiecePort } from "../port.ts";
import type { PieceRead } from "./read.ts";
import { pausedAs } from "./refused.ts";
import { waitsForYes } from "./standing.ts";

/** Returns the acts on a card as it was read for a page, and on the ask that the page draws, each sent by the page's one sender. */
export function actsOf(
  credentials: Credentials,
  page: { readonly org: string; readonly ask: Asking | undefined } & Pick<
    PiecePort,
    "now" | "zone"
  >,
  read: PieceRead,
  send: Send,
): Acts {
  const { org, ask } = page;
  const { card, names } = read;
  const to = { org, card: card.id, revision: card.revision };
  const brief_revision = revisionOf(card);
  const { answer, accept, takeOver } = actsOn(credentials, to, send);
  const comment = (body: string): Done =>
    send("comment", { ...to, revision: "any" }, { body }, (at, sent) =>
      cards.comment(credentials, at, { comment: at.key, ...sent }),
    );
  return {
    answer: (option) => answer(ask?.ask ?? "", option),
    accept: () => accept(brief_revision),
    // no command asks for a brief to be changed: the words are a comment, which its agent reads
    askForChanges: comment,
    pause: async () =>
      pausedAs(
        await send("pause", to, {}, (at, sent) => cards.pause(credentials, at, sent)),
        page,
        names.said,
      ),
    resume: () => send("resume", to, {}, (at, sent) => cards.resume(credentials, at, sent)),
    takeOver,
    handBack: () => send("hand back", to, {}, (at, sent) => cards.handBack(credentials, at, sent)),
    close: (why) =>
      waitsForYes(card)
        ? send("decline", to, { brief_revision, reason: why }, (at, sent) =>
            cards.decline(credentials, at, sent),
          )
        : send(
            "close",
            to,
            { how: "not_planned" satisfies KnownClosing, ...(why === "" ? {} : { words: why }) },
            (at, sent) => cards.close(credentials, at, sent),
          ),
    reopen: (reason) =>
      send("reopen", to, { reason }, (at, sent) => cards.reopen(credentials, at, sent)),
    comment,
  };
}
