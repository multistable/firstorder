// SPDX-License-Identifier: Apache-2.0
// What the page says of a piece, from its card as it was read.
import type { CardView } from "firstorder/contracts/card-view";

import type { Asking, Brief, Piece } from "../port.ts";
import { activityOf } from "./activity.ts";
import type { PieceRead } from "./read.ts";
import { standingOf } from "./standing.ts";

/** Returns a card's brief, or what it asks for while no brief is handed in, by its paragraphs. */
function briefOf({ body, brief, comments }: CardView): Brief {
  const whole = comments.find(({ comment }) => comment === brief?.comment)?.body ?? body;
  const [opens = "", ...rest] = whole.trim().split(/\n\s*\n/u);
  return { opens, rest };
}

/** Returns what the page says of a card, of whose asks it draws one: that at which it was opened, or else the one that it asks. */
export function pieceFrom(
  read: PieceRead,
  { asks, opened }: Readonly<Record<"asks" | "opened", Asking | undefined>>,
): Piece {
  const { card, board, names } = read;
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
