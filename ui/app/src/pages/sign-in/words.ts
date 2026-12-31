// SPDX-License-Identifier: Apache-2.0
// Words of sign-in for its port's facts: who invited, and why nobody was signed in. The page's other words
// stand in the parts that draw them.
import type { Invited, Refused } from "./port.ts";

/** Returns the sentence that says who invited the person, and as what. */
export function invitedBy({ by, as }: Invited): string {
  return `${by} invited you as ${as}.`;
}

/**
 * Returns what the page says to whoever was not signed in: that they were not, and what they do next. The
 * address carries the refusal's code alone, and the page words it. A code stands for several cases, and no
 * sentence tells which it was: nobody learns from the page who is a member, or which organisations there are.
 */
export function refusedFor({ refusal, organisation }: Refused): string {
  switch (refusal) {
    case "not_signed_in":
      return organisation === undefined
        ? "You were not signed in. See that the organisation's name is right, and start again, from your invitation's link if you have one. If it goes on, ask an admin of the organisation."
        : `You were not signed in to ${organisation}. Start again, from your invitation's link if you have one. If it goes on, ask an admin of ${organisation}.`;
    case "away":
      return "You were not signed in, because the service that checks who you are does not answer as it should. Try again later. If it goes on, tell whoever runs this program.";
    case "busy":
      return "You were not signed in, because the database did not answer. Try again in a minute.";
    case "bug":
      return "You were not signed in, because of a fault in the program. Try again. If it goes on, tell whoever runs it.";
  }
}
