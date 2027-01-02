// SPDX-License-Identifier: Apache-2.0
// Which acts a piece takes as it stands, which of them answer what it asks, what it is owed still, and what a yes to
// it is to.
import type { KnownAskKind } from "firstorder/contracts/asks-page";
import type { KnownRole } from "firstorder/contracts/card-view";
import type { KnownStateCode } from "firstorder/contracts/card-why";
import type { FeedItem } from "firstorder/contracts/feed";

import { revisionOf } from "../../../shell/server/calls.ts";
import type { AskedAt, AskedIn } from "../../../shell/server/rows.ts";
import type { Acts, Asking } from "../port.ts";
import { type PieceRead, textOf } from "./read.ts";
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

/** Returns the acts that answer the ask which the page draws, whosever that is to answer. Where nothing at all is asked, it is the yes, if the server says that the piece has none; beside an open ask that the page does not draw there is no such yes, since the ask comes first. */
export function answersOf({ asks, why }: PieceRead, ask: Asking | undefined): readonly Sent[] {
  switch (ask?.kind) {
    case "question":
      return ["answer"];
    case "brief":
      return ["accept", "askForChanges"];
    case undefined:
      return asks.length === 0 && NO_YES.some((known) => known === why?.code) ? ["accept"] : [];
  }
}

/** Whether a card that leaves a role which waits for a yes has one then, by the role that it goes into. Into any other it goes as it was. */
const LEAVES: ReadonlyMap<string | undefined, boolean> = new Map<KnownRole, boolean>([
  ["waiting_to_start", true],
  ["dropped", false],
]);

/** Returns whether a line of a card's gives it a yes or a no, and nothing of one that gives neither. A move is either, whoever made it: a person's says it, and the program's follows what was said; and the one that withdraws a card, which says neither, closes it. */
function isYes(line: FeedItem): boolean | undefined {
  switch (line.kind) {
    case "card.accepted":
      return true;
    case "card.declined":
      return false;
    case "card.moved":
      return waitsForYes({ role: textOf(line, "from") ?? "" })
        ? LEAVES.get(textOf(line, "to"))
        : undefined;
    default:
      return undefined;
  }
}

/** Returns what a piece is owed still, by the places where its page takes that: at the head its yes, while it is open and has none; and at each open ask the answer, whichever of them the page draws. */
export function owedTo({ card, asks, lines }: PieceRead): readonly string[] {
  const hasYes = lines.flatMap((line) => isYes(line) ?? []).at(-1) === true;
  const yes = card.closed === undefined && !hasYes ? ["head"] : [];
  return [...yes, ...asks.map(({ ask }) => `ask ${ask}`)];
}

/** Returns the places at which a piece's yes is given, as its page names them: the head, and each open ask for it. */
function placesOfYes({ asks }: PieceRead): readonly string[] {
  const forIt = asks.filter(({ kind }) => kind === ("acceptance" satisfies KnownAskKind));
  return ["head", ...forIt.map(({ ask }) => `ask ${ask}`)];
}

/**
 * Returns what the page's yes is to: what its reader was first `shown`, or nothing where the page takes no yes. What
 * they are shown begins as the page first offers the yes, at every place where it is given by then, since the ask for
 * it may go with no answer and leave it to the head; and it stays at each while it is owed there. An ask that is put
 * later begins anew: it asks of the brief as it stands. The server's code says for a while that a piece waits for
 * something else, as its news gathers or it is paused, and that is when its brief may be written anew.
 */
export function yesOf(
  read: PieceRead,
  ask: Asking | undefined,
  shown: (read: AskedIn, owed: AskedIn) => AskedIn,
): AskedAt | undefined {
  const { card } = read;
  const at = ask === undefined ? "head" : `ask ${ask.ask}`;
  const now = { card: card.id, revision: card.revision, brief: revisionOf(card) };
  const isOffered = ask?.whose === undefined && answersOf(read, ask).includes("accept");
  const as = (places: readonly string[]): AskedIn => new Map(places.map((one) => [one, now]));
  return shown(as(isOffered ? placesOfYes(read) : []), as(owedTo(read))).get(at);
}
