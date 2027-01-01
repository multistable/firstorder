// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as caller from "../contracts/caller.ts";
import { type Credentials, send } from "../send.ts";

/** Tells a caller who they are, by the credential that they showed: its organisation, with the name and the zone that the organisation goes by; the caller's sort; their actor, with a person's name and address; and when the credential ends. Its path names no organisation, since the credential's own is the one that it answers for. It says nothing of anybody else, and nothing of what the caller may do. Whoever calls asks of themselves alone, and it asks no permission. */
export function read(credentials: Credentials): Promise<caller.Answered | caller.Refused> {
  return send(credentials, { method: "GET", path: "/v1/caller", parts: {} });
}
