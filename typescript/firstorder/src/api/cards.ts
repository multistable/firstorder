// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as cardView from "../contracts/card-view.ts";
import type * as cardWhy from "../contracts/card-why.ts";
import type * as cardsPage from "../contracts/cards-page.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Lists a page of the open cards that the caller may read, the newest first, and beside it how many stand in the columns of each role and since when the oldest does, over every page. Each name of the query that is given narrows both further, but `role`, which narrows the page alone. A card that the read of a card would not show the caller is in no page and in no count, and nothing in the answer says so; one on a board that the policy hides is listed only where `board` names that board. Where more follow, the page's `after` says after which card the next begins: ask again with it, and with the rest of the query as it was. It asks the permission `card.read`. */
export function list(
  credentials: Credentials,
  at: parameters.Org &
    parameters.OfBoard &
    parameters.OfRole &
    parameters.OfOwner &
    parameters.OfHolder &
    parameters.OfTag &
    parameters.OfType &
    parameters.Limit &
    parameters.AfterCard,
): Promise<cardsPage.Answered | cardsPage.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/cards",
    parts: { org: at.org },
    query: {
      board: at.ofBoard,
      role: at.ofRole,
      owner: at.ofOwner,
      holder: at.ofHolder,
      tag: at.ofTag,
      type: at.ofType,
      limit: at.limit,
      after: at.afterCard,
    },
  });
}

/** Reads a card. It asks the permission `card.read`. */
export function read(
  credentials: Credentials,
  at: parameters.Org & parameters.Card,
): Promise<cardView.Answered | cardView.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/cards/{card}",
    parts: { org: at.org, card: at.card },
  });
}

/** Says why a card waits: what holds of it, whom it waits on, and since when; and, while an agent has the card, when it was last heard to run and what it says that it does. It asks the permission `card.read`. */
export function why(
  credentials: Credentials,
  at: parameters.Org & parameters.Card,
): Promise<cardWhy.Answered | cardWhy.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/cards/{card}/why",
    parts: { org: at.org, card: at.card },
  });
}

/** Each command of the collection. */
export * from "./cards-commands.ts";
export * from "./cards-commands-2.ts";
