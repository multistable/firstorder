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

/** Ends a token before its time, by its id, and answers it as it then stands: each request that shows it afterwards is refused, and one that it had opened is carried out. A person's own is each of their laptops', and an automation's is the one that it was given. One that has ended already is answered as it stands, and nothing is written. A caller who lacks the permission is refused in the same words whether the id is another's token's or no token's. It reads no query, and is refused with one, so that no token is ended for whoever asks what its end would do. What is the caller's own asks no permission. It asks the permission `token.manage`. */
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
