// SPDX-License-Identifier: Apache-2.0
// Where a piece stands, as the server says it of its card, and what it asks of the reader.
import type { KnownAskKind, ListedAsk } from "firstorder/contracts/asks-page";
import type {
  AlsoPausedView,
  CardView,
  KnownAddressee,
  KnownClosing,
  KnownPart,
  KnownRole,
  KnownVia,
} from "firstorder/contracts/card-view";
import type { KnownStateCode } from "firstorder/contracts/card-why";
import type { KnownPermission } from "firstorder/contracts/permissions";

import { optionsOf } from "../../../shell/server/calls.ts";
import type { Asking, Standing, Whose } from "../port.ts";
import { type PieceRead, textOf } from "./read.ts";

/** Returns whether a card waits for a person's yes. Until it has one it ends by a decline, and the server refuses to close it as not planned. */
export function waitsForYes({ role }: Pick<CardView, "role">): boolean {
  const roles: readonly KnownRole[] = ["intake", "waiting_for_yes"];
  return roles.some((known) => known === role);
}

/** The parts of those for whom an ask to everyone waits. Whoever only wrote on the card, or made it for somebody else, is none of them. */
const ANYONE: readonly KnownPart[] = ["owner", "reporter", "holder", "engineer"];

/** Returns whether an ask waits for somebody who has these parts on its card. */
function isFor({ to }: ListedAsk, parts: readonly string[]): boolean {
  switch (to) {
    case "everyone" satisfies KnownAddressee:
      return ANYONE.some((part) => parts.includes(part));
    case "reporter" satisfies KnownAddressee:
    case "engineer" satisfies KnownAddressee:
      return parts.includes(to);
    default:
      return false;
  }
}

/** Returns the actor whom an ask is for, or nothing where it is for more than one. */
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

/** Returns whose an ask is, of one that the server lets its reader not answer; and nothing of one that is put to them, or to everyone, and that their role does not hold, since the page says then what their role lacks. */
function whoseOf(
  { card, names, reader }: PieceRead,
  { ask, kind, to }: ListedAsk,
): Whose | undefined {
  const { holds = [], answers = [] } = card.may ?? {};
  const asks: KnownPermission =
    kind === ("acceptance" satisfies KnownAskKind) ? "card.accept" : "card.answer";
  const whose = addressee(card, to);
  const isAnothers = whose !== undefined && whose !== reader;
  if (answers.includes(ask) || (!isAnothers && !holds.includes(asks))) {
    return undefined;
  }
  return whose === undefined ? "everyone" : { name: names.said(whose), you: whose === reader };
}

/** Returns an ask as the page draws it; nothing for one whose words the reader may not read, or of a kind that no board of a piece draws. */
function askingOf(read: PieceRead, listed: ListedAsk): readonly Asking[] {
  const { kind = "", ask, asked, question } = listed;
  if (question === undefined) {
    return [];
  }
  const whose = whoseOf(read, listed);
  const put = { ask, asked, ...(whose === undefined ? {} : { whose }) };
  switch (kind) {
    case "question" satisfies KnownAskKind:
      return [{ kind: "question", ...put, question, options: optionsOf(listed) }];
    case "acceptance" satisfies KnownAskKind:
      return [{ kind: "brief", ...put, why: question }];
    default:
      return [];
  }
}

/** Returns what a piece asks of the reader: each of its open asks that waits for them, those that hold its work up first, and the older before the newer. */
export function asksOf(read: PieceRead): readonly Asking[] {
  const { card, asks, reader } = read;
  const parts = card.people?.find(({ actor }) => actor === reader)?.parts ?? [];
  const holdsUp = ({ ask }: ListedAsk): boolean =>
    card.asks.some((one) => one.ask === ask && one.put?.blocking === true);
  return asks
    .filter((one) => isFor(one, parts))
    .toSorted((one, other) => Number(holdsUp(other)) - Number(holdsUp(one)))
    .flatMap((one) => askingOf(read, one));
}

/** Returns the ask at which the page's address opens it: a question that offers options, or the yes to the brief, where that waits for the reader. */
export function openedAt(asks: readonly Asking[], name: string | undefined): Asking | undefined {
  return asks.find((one) => one.ask === name && (one.kind === "brief" || one.options.length > 0));
}

/** The doors that a person's acts come through, those of the agent on their own laptop among them. */
const PERSONS: readonly KnownVia[] = ["page", "cli", "laptop", "linear", "slack"];

/** Returns whether an act came through one of them. */
function isPersons(via: string | undefined): boolean {
  return PERSONS.some((known) => known === via);
}

/** Returns each pause by which a card stands paused, the first first; none where one of them is no person's, as the program's own, which no board draws. */
export function pausesOf({ paused }: CardView): readonly AlsoPausedView[] {
  const pauses = paused === undefined ? [] : [paused, ...(paused.also ?? [])];
  return pauses.every(({ via }) => isPersons(via)) ? pauses : [];
}

/** Returns whether a person holds a card. */
export function isHeldBy({ holder }: CardView, person: string): boolean {
  return "actor" in holder && holder.actor === person;
}

/** Returns that a piece is paused, as the boards draw it, or nothing where they do not. */
function pausedOf({ card, names, reader }: PieceRead): Standing | undefined {
  const [first, ...also] = pausesOf(card).map(({ by, at }) => ({
    by: { name: names.said(by), you: by === reader },
    at,
  }));
  return first === undefined ? undefined : { kind: "paused", ...first, also };
}

/** Returns that a tag holds a piece, as its board draws it, by the last line that put the tag on; or nothing where the reader is told of none, or not by what person's name. */
function heldOf({ why, lines, names, reader }: PieceRead): Standing | undefined {
  const tag = why?.policy?.key;
  const put = lines.findLast((one) => one.kind === "tag.added" && textOf(one, "tag") === tag);
  const { actor, at, via } = put ?? {};
  const name = actor === undefined || !isPersons(via) ? undefined : names.given(actor);
  return tag === undefined || at === undefined || name === undefined
    ? undefined
    : { kind: "held", tag, by: { name, you: actor === reader }, at };
}

/** Returns that a piece closed with an answer, or nothing where it closed otherwise, or where the reader may not read the answer. */
function answeredOf({ card: { closed }, lines }: PieceRead): Standing | undefined {
  const line = lines.findLast(({ kind }) => kind === "card.closed");
  const answer = line === undefined ? undefined : textOf(line, "words");
  return closed?.how === ("answer" satisfies KnownClosing) && answer !== undefined
    ? { kind: "answered", at: closed.at, answer, evidence: [] }
    : undefined;
}

/**
 * Returns whether the ask that the page draws is the very one that the server's sentence is about. Of a card that
 * waits for an answer that is the ask which was put first, whatever it asks, and never one of words that are held,
 * since the server tells of the card as if no such ask were there. An ask whose words are kept from the reader counts
 * too: where one was put before the ask that is drawn, the sentence is about that one, and stays. Of a card that waits
 * for a yes it is the brief's.
 */
function isOfThis({ why, asks }: PieceRead, drawn: Asking | undefined): boolean {
  switch (why?.code ?? "") {
    case "asked" satisfies KnownStateCode:
      return (
        drawn !== undefined &&
        asks.find(({ kind }) => kind !== ("held" satisfies KnownAskKind))?.ask === drawn.ask
      );
    case "awaits_yes" satisfies KnownStateCode:
      return drawn?.kind === "brief";
    default:
      return false;
  }
}

/** What a piece waits for to which no comment brings an agent: a person's sign-off, its landing, and the person to whom it was put. */
const QUIET: readonly KnownStateCode[] = ["awaits_signoff", "landing", "put_to_a_person"];

/**
 * Returns where a piece stands: by the server's own code for it, and by no second rule. Seven of the codes have a
 * signed board, each where the rest of what the board says is known. Two of these are about an ask, and where the
 * page draws that ask nothing is said beside it, as on their boards. Of every other piece the page says the server's
 * sentence as it comes, or none where the server would not say where the piece stands.
 */
export function standingOf(read: PieceRead, drawn: Asking | undefined): Standing {
  const { card, why, reader } = read;
  const isQuiet = card.closed !== undefined || QUIET.some((known) => known === why?.code);
  const said: Standing = {
    kind: "said",
    says: isOfThis(read, drawn) ? undefined : why?.says,
    ...(isQuiet ? { quiet: true } : {}),
  };
  switch (why?.code ?? "") {
    case "held_by_tag" satisfies KnownStateCode:
      return heldOf(read) ?? said;
    case "paused" satisfies KnownStateCode:
      return pausedOf(read) ?? said;
    case "taken" satisfies KnownStateCode:
      return isHeldBy(card, reader) && card.closed === undefined ? { kind: "taken-over" } : said;
    case "in_line" satisfies KnownStateCode:
      return { kind: "waiting" };
    case "closed" satisfies KnownStateCode:
      return answeredOf(read) ?? said;
    default:
      return said;
  }
}
