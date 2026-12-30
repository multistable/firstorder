// SPDX-License-Identifier: Apache-2.0
// The acts of a piece's page, each by one command of the TypeScript client's.
import * as cards from "firstorder/api/cards";
import type { Answered, Refused as CommandRefused } from "firstorder/contracts/committed";
import { type Credentials, Unanswered } from "firstorder/send";
import type { Refused } from "firstorder-kit/refusal";

import type { Done } from "../../../shell/port.ts";
import type { Acts } from "../port.ts";
import type { Lacking } from "./lacking.ts";
import { type PieceRead, written } from "./read.ts";
import { openAsk } from "./standing.ts";

/** Returns what a call that has no answer is refused with, in the client's own words; any other fault is thrown on. */
export function unanswered(error: unknown): Refused {
  if (error instanceof Unanswered) {
    return { message: error.message };
  }
  throw error;
}

/** Sends a command under a key made for it. `says` is what tells one command from another. */
type Send = (says: string, call: (key: string) => Promise<Answered | CommandRefused>) => Done;

/**
 * Returns what sends commands. One that no answer came to may have been written all the same, so it
 * keeps its key: the reader who takes the same act again does not take it twice.
 */
function sender(): Send {
  const kept = new Map<string, string>();
  return async (says, call) => {
    const key = kept.get(says) ?? crypto.randomUUID();
    kept.set(says, key);
    try {
      const answer = await call(key);
      kept.delete(says);
      return answer.ok ? "done" : written(answer);
    } catch (error) {
      return unanswered(error);
    }
  };
}

/** Returns the acts on a card as it was read. */
export function actsOf(
  credentials: Credentials,
  org: string,
  read: PieceRead,
  lacking: Lacking,
): Acts {
  const send = sender();
  const { id: card, brief } = read.card;
  const ask = openAsk(read, "question", lacking.reader)?.ask ?? "";
  const comment = (body: string): Done =>
    send(`comment ${body}`, (key) =>
      cards.comment(credentials, { org, card, key }, { comment: key, body }),
    );
  return {
    answer: (option) =>
      send(`answer ${option}`, (key) =>
        cards.answer(credentials, { org, card, key }, { ask, option }),
      ),
    accept: () =>
      send("accept", (key) =>
        cards.accept(credentials, { org, card, key }, { brief_revision: brief?.revision ?? 0 }),
      ),
    // no command asks for a brief to be changed: the words are a comment, which its agent reads
    askForChanges: comment,
    pause: lacking.pause,
    resume: lacking.resume,
    takeOver: () => send("take", (key) => cards.take(credentials, { org, card, key }, {})),
    handBack: () => send("hand back", (key) => cards.handBack(credentials, { org, card, key }, {})),
    clear: lacking.clear,
    close: (why) =>
      send(`close ${why}`, (key) =>
        cards.close(
          credentials,
          { org, card, key },
          { how: "not_planned", ...(why === "" ? {} : { words: why }) },
        ),
      ),
    reopen: (reason) =>
      send(`reopen ${reason}`, (key) => cards.reopen(credentials, { org, card, key }, { reason })),
    comment,
  };
}
