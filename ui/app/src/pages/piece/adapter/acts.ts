// SPDX-License-Identifier: Apache-2.0
// The acts of a piece's page, each by one command of the TypeScript client's.
import * as cards from "firstorder/api/cards";
import type { Answered, Refused as CommandRefused } from "firstorder/contracts/committed";
import type { Credentials } from "firstorder/send";

import type { Done } from "../../../shell/port.ts";
import type { Acts } from "../port.ts";
import type { Lacking } from "./lacking.ts";
import { type PieceRead, written } from "./read.ts";
import { restsOn, waitsForYes } from "./standing.ts";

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

/** Sends a command under a key made for it. `says` is what tells one command from another. */
type Send = (says: string, call: (key: string) => Promise<Answered | CommandRefused>) => Done;

/**
 * Returns what sends commands. One that no answer came to, or whose refusal says that it is worth
 * trying again, may have been written all the same, so it keeps its key: the reader who takes the same
 * act again does not take it twice. Whatever goes wrong ends as a refusal, and nothing is thrown.
 */
function sender(): Send {
  const kept = new Map<string, string>();
  return async (says, call) => {
    try {
      const key = kept.get(says) ?? keyed();
      kept.set(says, key);
      const answer = await call(key);
      if (answer.ok || !answer.error.retryable) {
        kept.delete(says);
      }
      return answer.ok ? "done" : written(answer);
    } catch (error) {
      return { message: error instanceof Error ? error.message : String(error) };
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
  const ask = restsOn(read, lacking.reader)?.ask ?? "";
  // a revision counts from 1, and the server judges a card that has no brief on none
  const brief_revision = brief?.revision ?? 1;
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
      send("accept", (key) => cards.accept(credentials, { org, card, key }, { brief_revision })),
    // no command asks for a brief to be changed: the words are a comment, which its agent reads
    askForChanges: comment,
    pause: lacking.pause,
    resume: lacking.resume,
    takeOver: () => send("take", (key) => cards.take(credentials, { org, card, key }, {})),
    handBack: () => send("hand back", (key) => cards.handBack(credentials, { org, card, key }, {})),
    clear: lacking.clear,
    close: (why) =>
      send(`close ${why}`, (key) =>
        waitsForYes(read.card)
          ? cards.decline(credentials, { org, card, key }, { brief_revision, reason: why })
          : cards.close(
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
