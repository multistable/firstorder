// SPDX-License-Identifier: Apache-2.0
// The adapter of a piece's page: its port, by the calls of the TypeScript client. What the server does
// not answer yet the caller gives, as `lacking.ts` names it, and the app has none to give: so nothing in
// the app draws the page by it, and no link leads there.
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import { type Reading, type Send, unanswered } from "../../../shell/calls.ts";
import type { Acts, PiecePort } from "../port.ts";
import { actsOf } from "./acts.ts";
import { pieceFrom } from "./facts.ts";
import type { Lacking } from "./lacking.ts";
import { mayOf } from "./may.ts";
import { type PieceRead, readPiece } from "./read.ts";
import { drawnAsk, openedAsk, standingOf } from "./standing.ts";

/** Which piece is read, by its key, and when; and the id of the ask that the page's address names, where it names one. */
export interface At {
  readonly org: string;
  readonly piece: string;
  readonly ask?: string | undefined;
  readonly now: string;
}

/** The port of a page that takes each act. */
export type Acting = PiecePort & { readonly acts: Acts };

/** Reads a piece, and gives its port, whose acts `send` sends: the page's one sender, the same for each reading. */
export async function pieceOf(
  credentials: Credentials,
  { org, piece: key, ask: name, now }: At,
  send: Send,
  lacking: Lacking,
): Promise<Reading<Acting>> {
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
  const opened = openedAsk(read, name);
  const ask = opened ?? drawnAsk(read, standing);
  const { organisation, actor, name: reader = lacking.name(actor) } = read.caller;
  const { zone } = organisation;
  const port: Acting = {
    organisation: organisation.name ?? org,
    reader,
    zone,
    now,
    search: lacking.search,
    piece: pieceFrom(read, standing, { ask, opened }, lacking),
    may: mayOf(read, ask, lacking),
    acts: actsOf(credentials, { org, now, zone, ask }, read, send, lacking),
  };
  return { kind: "drawn", port };
}
