// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as policy from "../contracts/policy.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Reads the policy in force whole: its number, and the text of each of its files as it was written, comments among it. A file that was never given is absent. After `policy.read` it asks `member.read`, `repository.read` and `settings.read` at the organisation, in this order, and it is refused by the first of the four that its caller lacks, so that it answers every file or none. It asks the permission `policy.read`. */
export function read(
  credentials: Credentials,
  at: parameters.Org,
): Promise<policy.Answered | policy.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/policy",
    parts: { org: at.org },
  });
}
