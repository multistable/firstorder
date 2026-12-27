// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as settings from "../contracts/settings.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Reads an organisation's settings: what the organisation wrote of them, and each value in force that it left out, with where that value comes from. The generation stays 1 while no write of the settings is taken, so the etag alone tells two states of them apart. It asks the permission `settings.read`. */
export function read(
  credentials: Credentials,
  at: parameters.Org,
): Promise<settings.Answered | settings.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/settings",
    parts: { org: at.org },
  });
}
