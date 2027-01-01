// SPDX-License-Identifier: Apache-2.0
// What the reader may do on a piece: each act of the page's by the permission that the server asks for it.
import type { KnownPermission } from "firstorder/contracts/permissions";

import type { May } from "../port.ts";
import type { Lacking } from "./lacking.ts";
import type { PieceRead } from "./read.ts";
import { type Open, waitsForYes } from "./standing.ts";

/**
 * Returns what the reader may do on a piece as it was read, and by which role; `ask` is the one that the
 * page draws, where it draws one. Whoever an ask is put to may answer it, whatever their role holds.
 */
export function mayOf(
  { card }: PieceRead,
  ask: Open | undefined,
  { may: { role, holds, answers } }: Lacking,
): May {
  const held = (permission: KnownPermission): boolean => holds.includes(permission);
  const asked = ask === undefined || answers.includes(ask.ask);
  return {
    role,
    holds: {
      answer: asked,
      accept: held("card.accept") && asked,
      askForChanges: held("card.comment"),
      pause: held("card.pause"),
      resume: held("card.pause"),
      takeOver: held("card.take"),
      handBack: held("card.take"),
      // no permission of it is published until its command comes
      restart: false,
      close: held(waitsForYes(card) ? "card.decline" : "card.close"),
      reopen: held("card.reopen"),
      comment: held("card.comment"),
    },
  };
}
