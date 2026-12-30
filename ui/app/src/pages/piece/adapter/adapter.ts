// SPDX-License-Identifier: Apache-2.0
// The adapter of a piece's page: its port, by the calls of the TypeScript client. What the server does
// not answer yet the caller gives, as `lacking.ts` names it, and the app has none to give: so nothing in
// the app draws the page by it, and no link leads there.
import type { CardView } from "firstorder/contracts/card-view";
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import { type Send, unanswered } from "../../../shell/calls.ts";
import type { Brief, Piece, PiecePort, Standing } from "../port.ts";
import { activityOf } from "./activity.ts";
import { actsOf } from "./acts.ts";
import type { Lacking } from "./lacking.ts";
import { type PieceRead, readPiece } from "./read.ts";
import { standingOf } from "./standing.ts";

/** Which piece is read, by its key, and when. */
export interface At {
  readonly org: string;
  readonly piece: string;
  readonly now: string;
}

/** What a reading gives: the port, the refusal of a call, or that the piece stands in a way that no signed board draws. */
export type Reading =
  | { readonly kind: "drawn"; readonly port: PiecePort }
  | { readonly kind: "refused"; readonly refused: RefusalDrawn }
  | { readonly kind: "undrawn" };

/** Returns a card's brief, or what it asks for while no brief is handed in, by its paragraphs. */
function briefOf({ body, brief, comments }: CardView): Brief {
  const whole = comments.find(({ comment }) => comment === brief?.comment)?.body ?? body;
  const [opens = "", ...rest] = whole.trim().split(/\n\s*\n/u);
  return { opens, rest };
}

/** Returns what the page says of a card that stands so. */
function pieceFrom(read: PieceRead, standing: Standing, lacking: Lacking): Piece {
  const { card } = read;
  const { name, within, spend, limit } = lacking;
  return {
    key: card.key,
    title: card.title,
    within,
    brief: briefOf(card),
    owner: card.owner === undefined ? undefined : name(card.owner),
    engineer: card.engineer === undefined ? undefined : name(card.engineer),
    spend,
    limit,
    standing,
    ...activityOf({ read, standing, lacking }),
    traced: false,
    checks: card.checks.map(({ set }) => ({
      check: set.check,
      stands: set.state.replaceAll("_", " "),
    })),
  };
}

/** Reads a piece, and gives its port, whose acts `send` sends: the page's one sender, the same for each reading. */
export async function pieceOf(
  credentials: Credentials,
  { org, piece: key, now }: At,
  send: Send,
  lacking: Lacking,
): Promise<Reading> {
  let read: PieceRead | RefusalDrawn;
  try {
    read = await readPiece(credentials, org, key);
  } catch (error) {
    return { kind: "refused", refused: unanswered(error) };
  }
  if (!("card" in read)) {
    return { kind: "refused", refused: read };
  }
  const standing = standingOf(read, lacking);
  if (standing === undefined) {
    return { kind: "undrawn" };
  }
  const port: PiecePort = {
    organisation: read.settings.name ?? org,
    reader: lacking.name(lacking.reader),
    zone: read.settings.zone ?? "UTC",
    now,
    search: lacking.search,
    piece: pieceFrom(read, standing, lacking),
    acts: actsOf(credentials, org, read, send, lacking),
  };
  return { kind: "drawn", port };
}
