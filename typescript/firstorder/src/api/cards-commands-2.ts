// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as commands from "../contracts/commands.ts";
import type * as committed from "../contracts/committed.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Gives a card's proof: what whoever gives it says ran on the card's change, one entry for each repository that it names. It asks the permission `card.proof`. */
export function proof(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Proof,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/proof",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Puts a build's question to an investigation of its own card. The investigation begins once the build's turn has ended. A build's turn sends it, of its own card and once its question before is settled, and nobody else. It asks the permission `card.ask`. */
export function consult(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Consult,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/consult",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Answers the consult that stands on a card, by a comment. A build of the card goes on once the turn has ended and nothing holds the comment. An investigation's turn sends it, of its own card and while a consult stands there, and nobody else. It asks the permission `card.comment`. */
export function handover(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Handover,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/handover",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}
