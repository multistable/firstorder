// SPDX-License-Identifier: Apache-2.0
// The acts of a piece's page, each by one command of the TypeScript client's.
import * as cards from "firstorder/api/cards";
import type { Credentials } from "firstorder/send";

import type { Send } from "../../../shell/calls.ts";
import type { Done } from "../../../shell/port.ts";
import type { Acts } from "../port.ts";
import type { Lacking } from "./lacking.ts";
import type { PieceRead } from "./read.ts";
import { restsOn, waitsForYes } from "./standing.ts";

/** Returns the acts on a card as it was read, each sent by the page's one sender. */
export function actsOf(
  credentials: Credentials,
  org: string,
  read: PieceRead,
  send: Send,
  lacking: Lacking,
): Acts {
  const { id, brief } = read.card;
  const to = { org, card: id };
  const ask = restsOn(read, lacking.reader)?.ask ?? "";
  // a revision counts from 1, and the server judges a card that has no brief on none
  const brief_revision = brief?.revision ?? 1;
  const comment = (body: string): Done =>
    send("comment", to, { body }, (at, sent) =>
      cards.comment(credentials, at, { comment: at.key, ...sent }),
    );
  return {
    answer: (option) =>
      send("answer", to, { ask, option }, (at, sent) => cards.answer(credentials, at, sent)),
    accept: () =>
      send("accept", to, { brief_revision }, (at, sent) => cards.accept(credentials, at, sent)),
    // no command asks for a brief to be changed: the words are a comment, which its agent reads
    askForChanges: comment,
    pause: lacking.pause,
    resume: lacking.resume,
    takeOver: () => send("take", to, {}, (at, sent) => cards.take(credentials, at, sent)),
    handBack: () => send("hand back", to, {}, (at, sent) => cards.handBack(credentials, at, sent)),
    clear: lacking.clear,
    close: (why) =>
      waitsForYes(read.card)
        ? send("decline", to, { brief_revision, reason: why }, (at, sent) =>
            cards.decline(credentials, at, sent),
          )
        : send(
            "close",
            to,
            { how: "not_planned", ...(why === "" ? {} : { words: why }) },
            (at, sent) => cards.close(credentials, at, sent),
          ),
    reopen: (reason) =>
      send("reopen", to, { reason }, (at, sent) => cards.reopen(credentials, at, sent)),
    comment,
  };
}
