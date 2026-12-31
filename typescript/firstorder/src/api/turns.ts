// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as turnHost from "../contracts/turn-host.ts";
import { type Call, type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Returns where the calls go that take these parameters, and what they send there beside a body. */
function atOrgCardTurn(
  at: parameters.Org & parameters.Card & parameters.Turn,
): Pick<Call, "headers" | "parts" | "query"> {
  return { parts: { org: at.org, card: at.card, turn: at.turn } };
}

/** Answers the work order of the attempt whose token the request shows, whole, as the attempt's claim handed it, as often as it is asked while the attempt is live. It is refused `not_live` once the program asked the attempt to go, or holds that its claim lapsed, or that it is gone. The attempt's turn host alone calls it, with the attempt's token, and it asks no permission. */
export function order(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn,
): Promise<turnHost.OrderAnswered | turnHost.Refused> {
  const path = "/v1/orgs/{org}/turns/{card}/{turn}/order";
  return send(credentials, { method: "GET", path, ...atOrgCardTurn(at) });
}

/** Keeps what the turn does now and what the attempt whose token the request shows has spent so far, and that the attempt was heard to run, the first time. It answers whether the attempt is to stop, and does so too once the attempt is not live, where another endpoint refuses. While the attempt goes on, it gives a token anew once less than half of the life of the one that is shown is left. A spend that is less than an earlier report's leaves that one as it was. The attempt's turn host alone calls it, with the attempt's token, and it asks no permission. */
export function report(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn,
  body: turnHost.ReportCall,
): Promise<turnHost.ReportAnswered | turnHost.Refused> {
  const path = "/v1/orgs/{org}/turns/{card}/{turn}/report";
  return send(credentials, { method: "POST", path, ...atOrgCardTurn(at), body });
}

/** Says how the attempt whose token the request shows has ended, with what it spent, once nothing of it runs. It is taken once the attempt is not live too. Sent again it is answered the same, and nothing more is kept. The attempt's turn host alone calls it, with the attempt's token, and it asks no permission. */
export function end(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn,
  body: turnHost.EndCall,
): Promise<turnHost.EndAnswered | turnHost.Refused> {
  const path = "/v1/orgs/{org}/turns/{card}/{turn}/end";
  return send(credentials, { method: "POST", path, ...atOrgCardTurn(at), body });
}
