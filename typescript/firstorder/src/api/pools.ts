// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as poolRunner from "../contracts/pool-runner.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Makes the runner that calls its pool's active one, in the place of the one before it. The pool's runner alone calls it, with the pool's token, and it asks no permission. */
export function runnerRegister(
  credentials: Credentials,
  at: parameters.Org & parameters.Pool,
  body: poolRunner.RegisterCall,
): Promise<poolRunner.RegisterAnswered | poolRunner.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/pools/{pool}/runner/register",
    parts: { org: at.org, pool: at.pool },
    body,
  });
}

/** Tells the program which attempts the pool holds, and hands the pool new ones to start and those to remove. It answers at once where there is something to hand, and else waits for as long as the call says, 30 seconds at most, and answers with nothing where nothing came, or where the program stops. The pool's runner alone calls it, with the pool's token, and it asks no permission. */
export function runnerClaim(
  credentials: Credentials,
  at: parameters.Org & parameters.Pool,
  body: poolRunner.ClaimCall,
): Promise<poolRunner.ClaimAnswered | poolRunner.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/pools/{pool}/runner/claim",
    parts: { org: at.org, pool: at.pool },
    body,
  });
}

/** Hands an attempt back that its runner lost, with what took it. The pool's runner alone calls it, with the pool's token, and it asks no permission. */
export function runnerReturn(
  credentials: Credentials,
  at: parameters.Org & parameters.Pool,
  body: poolRunner.ReturnCall,
): Promise<poolRunner.ReturnAnswered | poolRunner.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/pools/{pool}/runner/return",
    parts: { org: at.org, pool: at.pool },
    body,
  });
}

/** Says that the runner that calls makes no more calls, so that its pool has no active one until another registers. The pool's runner alone calls it, with the pool's token, and it asks no permission. */
export function runnerRetire(
  credentials: Credentials,
  at: parameters.Org & parameters.Pool,
  body: poolRunner.RetireCall,
): Promise<poolRunner.RetireAnswered | poolRunner.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/pools/{pool}/runner/retire",
    parts: { org: at.org, pool: at.pool },
    body,
  });
}
