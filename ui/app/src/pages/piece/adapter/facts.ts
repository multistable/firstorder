// SPDX-License-Identifier: Apache-2.0
// What the page says of a piece, from its card as it was read.
import type { CardView } from "firstorder/contracts/card-view";

import type { Brief, Piece, Standing } from "../port.ts";
import { activityOf } from "./activity.ts";
import type { Lacking } from "./lacking.ts";
import type { PieceRead } from "./read.ts";
import { askedAs, type Open } from "./standing.ts";

/** Returns a card's brief, or what it asks for while no brief is handed in, by its paragraphs. */
function briefOf({ body, brief, comments }: CardView): Brief {
  const whole = comments.find(({ comment }) => comment === brief?.comment)?.body ?? body;
  const [opens = "", ...rest] = whole.trim().split(/\n\s*\n/u);
  return { opens, rest };
}

/** Returns what the page says of a card that stands so, and of whose asks it draws one, at which it was opened or not. */
export function pieceFrom(
  read: PieceRead,
  standing: Standing,
  { ask, opened }: Readonly<Record<"ask" | "opened", Open | undefined>>,
  lacking: Lacking,
): Piece {
  const { card } = read;
  const { name, within, spend, limit } = lacking;
  return {
    key: card.key,
    title: card.title,
    within,
    brief: briefOf(card),
    owner: card.owner === undefined ? undefined : name(card.owner),
    engineer: card.engineer === undefined ? undefined : name(card.engineer),
    money: { spend, limit },
    standing,
    asks: ask === undefined ? undefined : askedAs(ask),
    opened: opened === undefined ? undefined : askedAs(opened),
    ...activityOf({ read, standing, ask, lacking }),
    traced: false,
    checks: card.checks.map(({ set }) => ({
      check: set.check,
      stands: set.state.replaceAll("_", " "),
    })),
  };
}
