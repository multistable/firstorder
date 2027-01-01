// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as repositories from "../contracts/repositories.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Lists a page of the repositories that an organisation's policy names, in the order of their ids and not in the order in which a change lands, each as the read of it answers it. Where more follow, the page's `after` says after which repository the next begins. It asks the permission `repository.read`. */
export function list(
  credentials: Credentials,
  at: parameters.Org & parameters.Limit & parameters.AfterId,
): Promise<repositories.ListAnswered | repositories.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/repositories",
    parts: { org: at.org },
    query: { limit: at.limit, after: at.afterId },
  });
}

/** Reads a repository that an organisation's policy names: its name and its number at the forge, what it requires and how it merges, and each value in force that it left out, with where that value comes from. A value that is the forge's to say is given none, since the program has not read it: what a repository then requires is not known, and is never nothing. It asks the permission `repository.read`. */
export function read(
  credentials: Credentials,
  at: parameters.Org & parameters.Repository,
): Promise<repositories.ReadAnswered | repositories.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/repositories/{repository}",
    parts: { org: at.org, repository: at.repository },
  });
}
