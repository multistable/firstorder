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
import type { Standing } from "../port.ts";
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
interface Open extends AskPut {
  readonly asked: string;
  readonly seq: number;
}

/** Returns the open asks of a kind that wait for the reader. */
function openAsks({ card, lines }: PieceRead, kind: KnownAskKind, reader: string): readonly Open[] {
  return card.asks.flatMap(({ ask, put, settled, to }) => {
    const line = lastLine(lines, "ask.put", "ask", ask);
    const waits =
      settled === undefined &&
      put?.kind === kind &&
      (to === ("everyone" satisfies KnownAddressee) || addressee(card, to) === reader);
    return waits && line?.at !== undefined ? [{ ...put, asked: line.at, seq: line.seq }] : [];
  });
}

/**
 * Returns the question that stands at the head of an open piece, or nothing where the piece rests on
 * none. It waits for the reader and offers options, and it is one that the card waits on: as the ask
 * itself says, or else the first, where the card's role is to wait on a person.
 */
export function restsOn(read: PieceRead, reader: string): Open | undefined {
  const open = openAsks(read, "question", reader).filter(({ options }) => options.length > 0);
  return (
    open.find(({ blocking }) => blocking) ??
    (standsIn(read.card, "needs_person") ? open[0] : undefined)
  );
}

/** The tags that say that a piece is held, the graver first. */
const HOLDS = ["quarantined", "paused"] as const;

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

/** Returns where a stopped or a paused piece stands, by the line that tagged it so. */
function held(
  { card, lines }: PieceRead,
  { name, reader, stopped }: Lacking,
): Standing | undefined {
  const hold = HOLDS.find((tag) => tagged(card, tag));
  const line = hold === undefined ? undefined : lastLine(lines, "tag.added", "tag", hold);
  if (line?.at === undefined || line.actor === undefined) {
    return undefined;
  }
  const { at, actor } = line;
  return hold === "quarantined"
    ? { kind: "quarantined", at, why: stopped }
    : { kind: "paused", by: { name: name(actor), you: actor === reader }, at };
}

/** Returns where a piece stands whose brief waits for the reader's yes, which no line gave since it was asked for. */
function briefed(read: PieceRead, reader: string): Standing | undefined {
  const { card, lines } = read;
  const [ask] = openAsks(read, "acceptance", reader);
  if (ask === undefined || card.brief === undefined || !waitsForYes(card)) {
    return undefined;
  }
  const accepted = lines.some(({ kind, seq }) => kind === "card.accepted" && seq > ask.seq);
  return accepted ? undefined : { kind: "brief", asked: ask.asked, why: ask.question };
}

/** Returns where a piece stands that waits for the reader's answer or acceptance. */
function asking(read: PieceRead, { reader }: Lacking): Standing | undefined {
  const ask = restsOn(read, reader);
  return ask === undefined
    ? briefed(read, reader)
    : {
        kind: "question",
        asked: ask.asked,
        question: ask.question,
        options: optionsOf(ask),
      };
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
    const mine = "actor" in card.holder && card.holder.actor === lacking.reader;
    return mine ? { kind: "taken-over" } : undefined;
  }
  return (
    asking(read, lacking) ?? (standsIn(card, "waiting_to_start") ? { kind: "waiting" } : undefined)
  );
}
