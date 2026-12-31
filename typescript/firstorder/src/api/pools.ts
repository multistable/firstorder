// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as poolRunner from "../contracts/pool-runner.ts";
import type * as pools from "../contracts/pools.ts";
import { type Call, type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Returns where the calls go that take these parameters, and what they send there beside a body. */
function atOrgPool(
  at: parameters.Org & parameters.Pool,
): Pick<Call, "headers" | "parts" | "query"> {
  return { parts: { org: at.org, pool: at.pool } };
}

/** Makes a pool of the id that the path names, and the token by which its runner calls. This answer alone shows the token, which lasts 90 days: the program keeps its hash, and no endpoint gives it back. Where the organisation has a pool of that id already it is refused `already_exists`, and that pool and its token stay as they are. It reads no query, and is refused with one, so that no pool is made for whoever asks what a making would do. It takes a laptop's token, or the sign-in of a person's browser: a token of any other type, an automation's among them, is refused `not_signed_in`. It asks the permission `pool.manage`. */
export function make(
  credentials: Credentials,
  at: parameters.Org & parameters.Pool & parameters.IfNoneMatch,
  body: pools.PoolWrite,
): Promise<pools.WriteAnswered | pools.Refused> {
  return send(credentials, {
    method: "PUT",
    path: "/v1/orgs/{org}/pools/{pool}",
    parts: { org: at.org, pool: at.pool },
    headers: { "if-none-match": at.ifNoneMatch },
    body,
  });
}

/** Makes the runner that calls its pool's active one, in the place of the one before it. The pool's runner alone calls it, with the pool's token, and it asks no permission. */
export function runnerRegister(
  credentials: Credentials,
  at: parameters.Org & parameters.Pool,
  body: poolRunner.RegisterCall,
): Promise<poolRunner.RegisterAnswered | poolRunner.Refused> {
  const path = "/v1/orgs/{org}/pools/{pool}/runner/register";
  return send(credentials, { method: "POST", path, ...atOrgPool(at), body });
}

/** Tells the program which attempts the pool holds, and hands the pool new ones to start and those to remove. It answers at once where there is something to hand, and else waits for as long as the call says, 30 seconds at most, and answers with nothing where nothing came, or where the program stops. The pool's runner alone calls it, with the pool's token, and it asks no permission. */
export function runnerClaim(
  credentials: Credentials,
  at: parameters.Org & parameters.Pool,
  body: poolRunner.ClaimCall,
): Promise<poolRunner.ClaimAnswered | poolRunner.Refused> {
  const path = "/v1/orgs/{org}/pools/{pool}/runner/claim";
  return send(credentials, { method: "POST", path, ...atOrgPool(at), body });
}

/** Hands an attempt back that its runner lost, with what took it. The pool's runner alone calls it, with the pool's token, and it asks no permission. */
export function runnerReturn(
  credentials: Credentials,
  at: parameters.Org & parameters.Pool,
  body: poolRunner.ReturnCall,
): Promise<poolRunner.ReturnAnswered | poolRunner.Refused> {
  const path = "/v1/orgs/{org}/pools/{pool}/runner/return";
  return send(credentials, { method: "POST", path, ...atOrgPool(at), body });
}

/** Says that the runner that calls makes no more calls, so that its pool has no active one until another registers. The pool's runner alone calls it, with the pool's token, and it asks no permission. */
export function runnerRetire(
  credentials: Credentials,
  at: parameters.Org & parameters.Pool,
  body: poolRunner.RetireCall,
): Promise<poolRunner.RetireAnswered | poolRunner.Refused> {
  const path = "/v1/orgs/{org}/pools/{pool}/runner/retire";
  return send(credentials, { method: "POST", path, ...atOrgPool(at), body });
}
