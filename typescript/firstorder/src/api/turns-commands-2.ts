// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as commands from "../contracts/commands.ts";
import type * as committed from "../contracts/committed.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Puts a build's question to an investigation of its own card. A build's turn sends it, once its question before is settled, and an investigation begins once that turn has ended. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function consult(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Consult,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/consult",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}
