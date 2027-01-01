// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as feed from "../contracts/feed.ts";
import { type Credentials, lines } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Reads a page of the feed: the organisation's log, in its order, as the caller may read it, 500 lines at most and then the page's end, whose `after` is the line after which the next page begins, whatever this one held. A line of a board is read by whoever holds the permission on that board; the organisation's own lines are read by its administrators, but its making, its pause and its resuming, which every member reads, and no guest. A line that the caller may not read is passed over, and nothing but numbers says so: a person who may read none is answered a page with no item, and is not refused. It asks the permission `board.read`. */
export function read(
  credentials: Credentials,
  at: parameters.Org & parameters.After & parameters.OfCard,
): Promise<AsyncGenerator<feed.FeedLine, void> | feed.Refused> {
  return lines(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/feed",
    parts: { org: at.org },
    query: { after: at.after, card: at.ofCard },
  });
}
