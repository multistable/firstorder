// SPDX-License-Identifier: Apache-2.0
// Where a piece stands, from what the server says of its card.
import type {
  AskPut,
  CardView,
  KnownAddressee,
  KnownAskKind,
  KnownClosing,
  KnownRole,
} from "firstorder/contracts/card-view";

import { optionsOf } from "../../../shell/calls.ts";
import type { Lacking } from "./lacking.ts";
import type { Asking, Standing } from "../port.ts";
import { lastLine, type PieceRead, textOf } from "./read.ts";

/** Returns the actor whom words or an ask are for, or nothing where they are for more than one. */
export function addressee(card: CardView, to: string): string | undefined {
  switch (to) {
    case "reporter" satisfies KnownAddressee:
      return card.reporter;
    case "engineer" satisfies KnownAddressee:
      return card.engineer;
    default:
      return undefined;
  }
}

/** Returns whether a card stands in one of these roles, each of them one that the contract knows. */
function standsIn({ role }: CardView, ...roles: readonly KnownRole[]): boolean {
  return roles.some((known) => known === role);
}

/** Returns whether a card waits for a person's yes. Until it has one it ends by a decline, and the server refuses to close it as not planned. */
export function waitsForYes(card: CardView): boolean {
  return standsIn(card, "intake", "waiting_for_yes");
}

/** An open ask, as it was put, with the instant and the number of the line that put it. */
export interface Open extends AskPut {
  readonly asked: string;
  readonly seq: number;
}

/** Returns the open asks of a kind that wait for the reader. */
function openAsks({ card, lines, caller }: PieceRead, kind: KnownAskKind): readonly Open[] {
  return card.asks.flatMap(({ ask, put, settled, to }) => {
    const line = lastLine(lines, "ask.put", "ask", ask);
    const waits =
      settled === undefined &&
      put?.kind === kind &&
      (to === ("everyone" satisfies KnownAddressee) || addressee(card, to) === caller.actor);
    return waits && line?.at !== undefined ? [{ ...put, asked: line.at, seq: line.seq }] : [];
  });
}

/** Returns the questions that wait for the reader, and offer them options. */
function questionsOf(read: PieceRead): readonly Open[] {
  return openAsks(read, "question").filter(({ options }) => options.length > 0);
}

/**
 * Returns the question that an open piece rests on, or nothing where it rests on none: one that the card
 * waits on, as the ask itself says, or else the first, where the card's role is to wait on a person.
 */
function restsOn(read: PieceRead): Open | undefined {
  const open = questionsOf(read);
  return (
    open.find(({ blocking }) => blocking) ??
    (standsIn(read.card, "needs_person") ? open[0] : undefined)
  );
}

/** Returns the ask to accept the brief as it stands, where that waits for the reader's yes, which no line gave since it was asked for. */
function yesAsked(read: PieceRead): Open | undefined {
  const { card, lines } = read;
  const [ask] = openAsks(read, "acceptance");
  if (ask === undefined || card.brief === undefined || !waitsForYes(card)) {
    return undefined;
  }
  return lines.some(({ kind, seq }) => kind === "card.accepted" && seq > ask.seq) ? undefined : ask;
}

/** Returns what an open piece waits for its reader's word on: the question that it rests on, or else the yes to its brief. */
function waitsOn(read: PieceRead): Open | undefined {
  return restsOn(read) ?? yesAsked(read);
}

/** Returns an open ask as the page draws it. */
export function askedAs({ kind, ask, asked, question, ...put }: Open): Asking {
  return kind === ("acceptance" satisfies KnownAskKind)
    ? { kind: "brief", ask, asked, why: question }
    : { kind: "question", ask, asked, question, options: optionsOf(put) };
}

/** Returns the ask that the page draws of a piece that stands so, where it draws one and was opened at none. */
export function drawnAsk(read: PieceRead, { kind }: Standing): Open | undefined {
  return kind === "said" ? waitsOn(read) : undefined;
}

/** Returns the ask of an open piece that the page's address names, where it waits for the reader still and is one that the page draws: nothing for one that is settled, or that is another person's, or for a name that no ask has. */
export function openedAsk(read: PieceRead, name: string | undefined): Open | undefined {
  const asks = read.card.closed === undefined ? [...questionsOf(read), yesAsked(read)] : [];
  return asks.find((one) => one !== undefined && one.ask === name);
}

/** The tags that say that a piece is held, the graver first. */
export const HOLDS = ["quarantined", "paused"] as const;

/** Returns whether a card carries a tag that has an effect. */
function tagged({ tags }: CardView, id: string): boolean {
  return tags.some(({ tag, plain }) => tag === id && !plain);
}

/** Returns where a closed piece stands: the one that closed with an answer has a signed board, and no other. */
function closedAs({ card, lines }: PieceRead, lacking: Lacking): Standing | undefined {
  const answer = lines.findLast(({ kind }) => kind === "card.closed");
  return card.closed?.how === ("answer" satisfies KnownClosing) && answer !== undefined
    ? {
        kind: "answered",
        at: card.closed.at,
        answer: textOf(answer, "words") ?? "",
        evidence: lacking.evidence,
      }
    : undefined;
}

/** Returns where a piece stands that was put aside or paused, by the line that tagged it so. */
function held({ card, lines, caller }: PieceRead, { name }: Lacking): Standing | undefined {
  const hold = HOLDS.find((tag) => tagged(card, tag));
  const line = hold === undefined ? undefined : lastLine(lines, "tag.added", "tag", hold);
  if (hold === undefined || line?.at === undefined || line.actor === undefined) {
    return undefined;
  }
  const { at, actor } = line;
  return hold === "paused"
    ? { kind: hold, by: { name: name(actor), you: actor === caller.actor }, at }
    : { kind: "said", says: undefined };
}

/**
 * Returns where a piece stands, or nothing where the server does not say it whole, as of an agent at
 * work, or no signed board draws it. A hold is said before anything else but the piece's end, so that a
 * piece that is paused while its agent still runs is said to be paused, and its agent is not told of.
 */
export function standingOf(read: PieceRead, lacking: Lacking): Standing | undefined {
  const { card } = read;
  if (card.closed !== undefined) {
    return closedAs(read, lacking);
  }
  if (HOLDS.some((tag) => tagged(card, tag))) {
    return held(read, lacking);
  }
  if (card.holder.who === "person") {
    const mine = "actor" in card.holder && card.holder.actor === read.caller.actor;
    return mine ? { kind: "taken-over" } : undefined;
  }
  if (waitsOn(read) !== undefined) {
    return { kind: "said", says: undefined };
  }
  return standsIn(card, "waiting_to_start") ? { kind: "waiting" } : undefined;
}
