// SPDX-License-Identifier: Apache-2.0
// Words of sign-in for its port's facts: who invited, and why nobody was signed in. The page's other words
// stand in the parts that draw them.
import type { Invited, Refused } from "./port.ts";

/** Returns the sentence that says who invited the person, and as what. */
export function invitedBy({ by, as }: Invited): string {
  return `${by} invited you as ${as}.`;
}

/**
 * Returns the sentence that says why nobody was signed in. Of a person whom the organisation does not know
 * it is the signed board's, which names the organisation. Of any other refusal, and where no organisation
 * is known to name, it is the fix that the server gives with that refusal, word for word.
 */
export function refusedFor({ refusal, organisation }: Refused): string {
  switch (refusal) {
    case "not_signed_in":
      return organisation === undefined
        ? "Start again: see that the organisation's id is right, and give the code whole, as whoever invited you sent it. If it goes on, ask an admin of the organisation."
        : `You cannot sign in to ${organisation}: there is no such organisation, or you are not one of its members.`;
    case "away":
      return "Ask to sign in again later; while it stays so, whoever runs the program finds in its log which case it is.";
    case "busy":
      return "Ask to sign in again once the store answers.";
    case "bug":
      return "Report the refusal, with the request that met it.";
  }
}
