// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as asksPage from "../contracts/asks-page.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Lists a page of what waits for the caller on the open cards that they may read, the one put first first: each ask that is not settled and is for its card's reporter or its engineer, where they are that person, or for everyone, where they own the card, reported it, hold it or are its engineer. With `card` it lists every ask of that card that is not settled, whomever it waits for. Beside the page stand the total, every board that holds one, and `place`, the log's last line at the reading. An ask on a board that the policy hides is listed as any other. One that is private stands without its words where the caller may not read them. Where more follow, the page's `after` says after which ask the next begins: ask again with it, and with the rest of the query as it was. It asks the permission `card.read`. */
export function list(
  credentials: Credentials,
  at: parameters.Org & parameters.AsksOfCard & parameters.Limit & parameters.AfterAsk,
): Promise<asksPage.Answered | asksPage.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/asks",
    parts: { org: at.org },
    query: { card: at.asksOfCard, limit: at.limit, after: at.afterAsk },
  });
}
