// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as commands from "../contracts/commands.ts";
import type * as committed from "../contracts/committed.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Gives a card's proof: what whoever gives it says ran on the card's change, one entry for each repository that it names. The attempt's turn host alone calls it, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function proof(
  credentials: Credentials,
  at: parameters.Org & parameters.TurnsCard & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Proof,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/proof",
    parts: { org: at.org, card: at.turnsCard, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Puts a build's question to an investigation of its own card. The investigation begins once the build's turn has ended. The attempt's turn host alone calls it, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. A build's turn alone sends it: an investigation's is refused it each time, `not_yours`. */
export function consult(
  credentials: Credentials,
  at: parameters.Org & parameters.TurnsCard & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Consult,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/consult",
    parts: { org: at.org, card: at.turnsCard, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Answers the consult that stands on a card, by a comment. A build of the card goes on once the turn has ended and nothing holds the comment. The attempt's turn host alone calls it, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. An investigation's turn alone sends it: a build's is refused it each time, `not_yours`. */
export function handover(
  credentials: Credentials,
  at: parameters.Org & parameters.TurnsCard & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Handover,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/handover",
    parts: { org: at.org, card: at.turnsCard, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}
