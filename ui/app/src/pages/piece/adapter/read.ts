// SPDX-License-Identifier: Apache-2.0
// What the piece's adapter reads of the server once it has the card, before any of it is a fact of the page's:
// where the card stands and why, its open asks, the name of its board and its lines of the feed; and how the
// page says who each of the people in these is.
import * as boards from "firstorder/api/boards";
import * as cards from "firstorder/api/cards";
import type { ListedAsk } from "firstorder/contracts/asks-page";
import type { CardView } from "firstorder/contracts/card-view";
import type { CardWhy } from "firstorder/contracts/card-why";
import type { FeedItem } from "firstorder/contracts/feed";
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import { alone, isRefused, type Lines, linesOf } from "../../../shell/server/calls.ts";
import { type Reader, waitingOf } from "../../../shell/server/reader.ts";

/** How the page says who somebody is, by their actor's id: as the server names them, or else by their part in the piece, and never by the id. */
export interface Names {
  /** Their name, or nothing where the server gives none. */
  readonly given: (actor: string) => string | undefined;
  /** Their name, or else their part, as `the reporter`. */
  readonly said: (actor: string) => string;
  /** The same, as a sentence opens with it. */
  readonly opens: (actor: string) => string;
}

/** What was read of a piece. */
export interface PieceRead {
  readonly card: CardView;
  /** Where it stands and why, or nothing where the server does not say. */
  readonly why: CardWhy | undefined;
  /** Its open asks, whomever each is for, the oldest first. */
  readonly asks: readonly ListedAsk[];
  /** What its board is called, or nothing where the reader may not read the board. */
  readonly board: string | undefined;
  /** Every line about it that the reader may read, the oldest first. */
  readonly lines: readonly FeedItem[];
  readonly names: Names;
  /** Who reads the page, by their actor's id. */
  readonly reader: string;
}

/** Returns how the page names the people of a card, and those who did what its lines say. */
function namesOf({ people = [] }: CardView, acted: Lines["people"]): Names {
  const names = new Map(
    [...acted, ...people].flatMap(({ actor, name }) => (name === undefined ? [] : [[actor, name]])),
  );
  const part = (actor: string): string | undefined =>
    people.find((one) => one.actor === actor)?.parts[0];
  const either = (actor: string, the: string, nobody: string): string => {
    const has = part(actor);
    return names.get(actor) ?? (has === undefined ? nobody : `${the} ${has}`);
  };
  return {
    given: (actor) => names.get(actor),
    said: (actor) => either(actor, "the", "somebody"),
    opens: (actor) => either(actor, "The", "Somebody"),
  };
}

/** Reads what the page draws of a card beside the card itself, or gives the first refusal. Where the server refuses to say where the card stands, or to show its board, that alone is left out. */
export async function readPiece(
  credentials: Credentials,
  { org, actor: reader }: Pick<Reader, "org" | "actor">,
  card: CardView,
): Promise<PieceRead | RefusalDrawn> {
  const { id, board, closed } = card;
  const [why, asked, held, told] = await Promise.all([
    alone(cards.why(credentials, { org, card: id })),
    // the list is of open cards alone
    closed === undefined ? waitingOf(credentials, { org, asksOfCard: id }) : { waiting: [] },
    alone(boards.read(credentials, { org, board })),
    linesOf(credentials, org, id),
  ]);
  if (isRefused(why)) {
    return why;
  }
  if (isRefused(asked)) {
    return asked;
  }
  if (isRefused(held)) {
    return held;
  }
  if (isRefused(told)) {
    return told;
  }
  return {
    card,
    why: why.read,
    asks: asked.waiting.flatMap(({ ask }) => (ask === undefined ? [] : [ask])),
    board: held.read === undefined ? undefined : (held.read.spec.name ?? board),
    lines: told.lines,
    names: namesOf(card, told.people),
    reader,
  };
}

/** Returns a text of a line's payload, or nothing where it holds none by that name. */
export function textOf({ payload }: FeedItem, name: string): string | undefined {
  const value = payload?.[name];
  return typeof value === "string" ? value : undefined;
}
