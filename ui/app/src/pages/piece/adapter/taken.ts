// SPDX-License-Identifier: Apache-2.0
// Which acts a piece takes as it stands, which of them answer what it asks, and what a yes to it is to.
import type { CardView } from "firstorder/contracts/card-view";
import type { KnownStateCode } from "firstorder/contracts/card-why";

import { revisionOf } from "../../../shell/server/calls.ts";
import type { AskedAt, AskedIn } from "../../../shell/server/rows.ts";
import type { Acts, Asking } from "../port.ts";
import type { PieceRead } from "./read.ts";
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
export function takenBy({ card, why }: PieceRead): readonly Sent[] {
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

/** The codes by which the server says that a piece has no yes: it waits for one, or was let go on with none. */
const NO_YES: readonly KnownStateCode[] = ["awaits_yes", "no_yes"];

/** Returns the acts that answer the ask which the page draws, where that is the reader's to answer. Where nothing at all is asked, it is the yes, if the server says that the piece has none; beside an open ask that the page does not draw there is no such yes, since the ask comes first. */
export function answersOf({ asks, why }: PieceRead, ask: Asking | undefined): readonly Sent[] {
  if (ask?.whose !== undefined) {
    return [];
  }
  switch (ask?.kind) {
    case "question":
      return ["answer"];
    case "brief":
      return ["accept", "askForChanges"];
    case undefined:
      return asks.length === 0 && NO_YES.some((known) => known === why?.code) ? ["accept"] : [];
  }
}

/** Returns what a yes to a card is to, as the card was read. */
function stands(card: CardView): AskedAt {
  return { card: card.id, revision: card.revision, brief: revisionOf(card) };
}

/** Returns what the page's yes is to as the card was read, by the place where the page takes it: the ask for it, or the head. Nothing where it takes none, so that what its reader is shown begins as the yes comes to be offered. */
export function yesOf(read: PieceRead, ask: Asking | undefined): AskedIn {
  const at = ask === undefined ? "head" : `ask ${ask.ask}`;
  return new Map(answersOf(read, ask).includes("accept") ? [[at, stands(read.card)]] : []);
}
