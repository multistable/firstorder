// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as turnHost from "../contracts/turn-host.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Answers the work order of the attempt whose token the request shows, whole, as the attempt's claim handed it, as often as it is asked while the attempt is live. It is refused `not_live` once the program asked the attempt to go, or holds that its claim lapsed, or that it is gone. The attempt's turn host alone calls it, with the attempt's token, and it asks no permission. */
export function order(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn,
): Promise<turnHost.OrderAnswered | turnHost.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/order",
    parts: { org: at.org, card: at.card, turn: at.turn },
  });
}
