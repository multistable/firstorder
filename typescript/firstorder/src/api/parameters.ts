// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as feed from "../contracts/feed.ts";
import type * as organisationId from "../contracts/organisation-id.ts";

/** The organisation, by its id: the one that the caller's token names. */
export interface Org {
  org: organisationId.OrganisationId;
}

/** The card, by its id or its key. */
export interface Card {
  card: string;
}

/** The pool, by its id: the one whose token its runner shows, or the one to make. */
export interface Pool {
  pool: string;
}

/** The tag, by its id. */
export interface Tag {
  tag: string;
}

/** The command's key, which the caller makes at random for each command: 1 to 255 visible ASCII characters. The same command sent again under it is answered as it was the first time, and writes nothing. */
export interface Key {
  key: string;
}

/** The revision of the card that the caller read. The command is refused `stale` where the card is at another. */
export interface Expect {
  expect?: number;
}

/** The line after which the page begins, by its `seq`: the `after` of the page before, which its end holds. Without it the page begins at the log's first line. */
export interface After {
  after?: feed.Seq;
}

/** The one card whose lines the page holds, by its id. Without it the page is of the whole log. */
export interface OfCard {
  ofCard?: feed.CardId;
}

/** The most objects that the page holds. Without it the page holds 100 at the most. A page may hold fewer than it is asked for, where more would pass the bytes that a client reads: its `truncated` says whether more follow. */
export interface Limit {
  limit?: number;
}

/** The id after which the page begins, in the order of the ids, whether an object has it or not: that of the last object of the page before. Without it the page begins at the collection's first object. */
export interface AfterId {
  afterId?: string;
}
