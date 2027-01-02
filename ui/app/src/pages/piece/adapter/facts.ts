// SPDX-License-Identifier: Apache-2.0
// What the page says of a piece, from its card as it was read.
import type { CardView } from "firstorder/contracts/card-view";

import type { Brief, Piece } from "../port.ts";
import { activityOf } from "./activity.ts";
import type { PieceRead } from "./read.ts";
import { asksOf, openedAt, standingOf } from "./standing.ts";

/** A text from its first character that is no white space to its last. A byte-order mark is white space to JavaScript, and is kept here: it hides in a text, and the page says so. */
const WRITTEN = /[\S\uFEFF](?:.*[\S\uFEFF])?/su;

/** Returns a card's brief, or what it asks for while no brief is handed in, by its paragraphs. */
function briefOf({ body, brief, comments }: CardView): Brief {
  const whole = comments.find(({ comment }) => comment === brief?.comment)?.body ?? body;
  const written = WRITTEN.exec(whole)?.[0] ?? "";
  const [opens = "", ...rest] = written.split(/\n[^\S\uFEFF]*\n/u);
  return { opens, rest };
}

/** Returns what the page says of a card, of whose asks it draws one: that at which it was opened, by the name that the page's address has of it, or else the first that waits for the reader. */
export function pieceFrom(read: PieceRead, name: string | undefined): Piece {
  const { card, board, names } = read;
  const waiting = asksOf(read);
  const [asks] = waiting;
  const opened = openedAt(waiting, name);
  const ask = opened ?? asks;
  const standing = standingOf(read, ask);
  return {
    key: card.key,
    title: card.title,
    within: board === undefined ? [] : [{ name: board }],
    brief: briefOf(card),
    owner: card.owner === undefined ? undefined : names.given(card.owner),
    engineer: card.engineer === undefined ? undefined : names.given(card.engineer),
    standing,
    asks,
    opened,
    activity: activityOf({ read, standing, ask }),
    earlier: false,
    traced: false,
    checks: card.checks.map(({ set }) => ({
      check: set.check,
      stands: set.state.replaceAll("_", " "),
    })),
  };
}
