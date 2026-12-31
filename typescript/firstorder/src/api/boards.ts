// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as boards from "../contracts/boards.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Lists a page of an organisation's boards, in the order of their ids, each as the read of it answers it: those on which its caller holds the permission, and no word of any other. An automation is asked `board.manage` in its place, and is listed every board. One that the policy hides is listed too, since the list is the configuration. Where more follow, the page's `after` says after which board the next begins. It asks the permission `board.read`. */
export function list(
  credentials: Credentials,
  at: parameters.Org & parameters.Limit & parameters.AfterId,
): Promise<boards.ListAnswered | boards.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/boards",
    parts: { org: at.org },
    query: { limit: at.limit, after: at.afterId },
  });
}

/** Reads a board of an organisation as it is configured: what its spec says, its name among it, and each value in force that it left out, with where that value comes from. The permission is asked on the board, and of an automation `board.manage` in its place. A closed board that is hidden from its caller is answered as one that is not there. It asks the permission `board.read`. */
export function read(
  credentials: Credentials,
  at: parameters.Org & parameters.Board,
): Promise<boards.ReadAnswered | boards.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/boards/{board}",
    parts: { org: at.org, board: at.board },
  });
}
