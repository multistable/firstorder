// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as tokens from "../contracts/tokens.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Lists a page of an organisation's tokens that have not ended, in the order of their ids: the laptops', the pools' and the automations', each with its id, its type, whose it is, when it was made and when it ends, and never its text, which was shown once, as it was made. An attempt's token is none of them. A caller who lacks the permission is answered with their own alone. Where more follow, the page's `after` says after which token the next begins. What is the caller's own asks no permission. It asks the permission `token.read`. */
export function list(
  credentials: Credentials,
  at: parameters.Org & parameters.Limit & parameters.AfterId,
): Promise<tokens.ListAnswered | tokens.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/tokens",
    parts: { org: at.org },
    query: { limit: at.limit, after: at.afterId },
  });
}

/** Ends a token before its time, by its id, and answers it as it then stands: each request that shows it afterwards is refused, and one that it had opened is carried out, but for a pool's `claim` that waits, which is handed nothing by a try that begins after the end. A person's own is each of their laptops', and an automation's is the one that it was given. One that has ended already is answered as it stands, and nothing is written. Whoever asks again by the very token that they ended is refused `token_ended`, which says that it was ended, and when. A pool is given one token, as it is made, and no request gives it another yet: once that one is ended, each later call of its runner is refused, and where the pool is the first that the organisation made, no turn is claimed there from then on, since every turn is offered to that one. No request gives a person another laptop's token either: where people do not sign in from a browser, whoever ends their last one is let in no more, unless `up` runs the server, which writes them another once it is run again. A caller who lacks the permission is refused in the same words whether the id is another's token's or no token's. It reads no query, and is refused with one, so that no token is ended for whoever asks what its end would do. What is the caller's own asks no permission. It asks the permission `token.manage`. */
export function end(
  credentials: Credentials,
  at: parameters.Org & parameters.Token,
): Promise<tokens.EndAnswered | tokens.Refused> {
  return send(credentials, {
    method: "DELETE",
    path: "/v1/orgs/{org}/tokens/{token}",
    parts: { org: at.org, token: at.token },
  });
}
