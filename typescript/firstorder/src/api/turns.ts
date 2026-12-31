// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as turnHost from "../contracts/turn-host.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Answers the card that the turn works on, as the turn may read it, with the people whom it names and the number of its last line, as often as it is asked while the attempt whose token the request shows is live. Private words for somebody else are left out, and no text holds a character that hides text; that one did is said beside it. It keeps nothing. It is refused `not_live` once the program asked the attempt to go, or holds that its claim lapsed, or that it is gone. The attempt's turn host alone calls it, with the attempt's token, and it asks no permission. */
export function card(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn,
): Promise<turnHost.CardAnswered | turnHost.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/card",
    parts: { org: at.org, card: at.card, turn: at.turn },
  });
}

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

/** Keeps what the turn does now and what the attempt whose token the request shows has spent so far, and that the attempt was heard to run, the first time. It answers whether the attempt is to stop, and does so too once the attempt is not live, where another endpoint refuses. While the attempt goes on, it gives a token anew once less than half of the life of the one that is shown is left. A spend that is less than an earlier report's leaves that one as it was. The attempt's turn host alone calls it, with the attempt's token, and it asks no permission. */
export function report(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn,
  body: turnHost.ReportCall,
): Promise<turnHost.ReportAnswered | turnHost.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/report",
    parts: { org: at.org, card: at.card, turn: at.turn },
    body,
  });
}

/** Says how the attempt whose token the request shows has ended, with what it spent, once nothing of it runs. It is taken once the attempt is not live too. Sent again it is answered the same, and nothing more is kept. The attempt's turn host alone calls it, with the attempt's token, and it asks no permission. */
export function end(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn,
  body: turnHost.EndCall,
): Promise<turnHost.EndAnswered | turnHost.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/end",
    parts: { org: at.org, card: at.card, turn: at.turn },
    body,
  });
}
