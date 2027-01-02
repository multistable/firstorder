// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as organisationState from "../contracts/organisation-state.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Reads how an organisation stands: its pause, while one stands, with since when, by whom, why, and how many turns are still to stop; whether its policy names a repository; and whether a turn was ever begun. The permission is asked at the organisation itself: whoever holds it on single boards alone, or by the role `member` alone, is refused. It asks the permission `board.read`. */
export function read(
  credentials: Credentials,
  at: parameters.Org,
): Promise<organisationState.Answered | organisationState.Refused> {
  return send(credentials, { method: "GET", path: "/v1/orgs/{org}/state", parts: { org: at.org } });
}
