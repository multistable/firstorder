// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as tags from "../contracts/tags.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Lists a page of the tags that an organisation's policy declares, in the order of their ids, each as the read of it answers it. Where more follow, the page's `after` says after which tag the next begins, and its `guidance` gives the next one's address. It asks the permission `policy.read`. */
export function list(
  credentials: Credentials,
  at: parameters.Org & parameters.Limit & parameters.AfterId,
): Promise<tags.ListAnswered | tags.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/tags",
    parts: { org: at.org },
    query: { limit: at.limit, after: at.afterId },
  });
}

/** Reads a tag that an organisation's policy declares: its meaning and its effects, and each value in force that it left out, with where that value comes from. It asks the permission `policy.read`. */
export function read(
  credentials: Credentials,
  at: parameters.Org & parameters.Tag,
): Promise<tags.ReadAnswered | tags.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/tags/{tag}",
    parts: { org: at.org, tag: at.tag },
  });
}
