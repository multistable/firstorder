// SPDX-License-Identifier: Apache-2.0
// The data that the signed boards of sign-in draw, as the page's port gives it: a port for each state.
// It is invented, and stands behind the page for the check alone.
import type { Done } from "../../shell/port.ts";
import type { Choosing, CommandLine, FirstSignIn, Refused, SignedOut } from "./port.ts";

/** Does nothing, and says that it was done. */
function done(): Done {
  return Promise.resolve("done");
}

/** Nobody is signed in to Quillmoor here. */
export const signedOut: SignedOut = {
  kind: "signed-out",
  organisation: "quillmoor",
  signIn: done,
  another: "#page-sign-in/choosing",
};

/** Mira Okafor invited the person. The board says the organisation by its name, which the style draws in capitals, as it draws an id. */
export const firstSignIn: FirstSignIn = {
  kind: "first-sign-in",
  organisation: "Quillmoor",
  invited: { by: "Mira Okafor", as: "an engineer" },
  join: done,
};

/** The person came to choose from another organisation's page, so there is one to go back to. */
export const choosing: Choosing = { kind: "choosing", goOn: done, cancel: done };

/** The person was not signed in to Northgate. */
export const refused: Refused = {
  kind: "refused",
  refusal: "not_signed_in",
  organisation: "northgate",
  back: "#page-sign-in/signed-out",
};

/** The same, since the issuer that people sign in at is away. */
export const refusedAway: Refused = { ...refused, refusal: "away" };

/** The same, since the store did not answer. */
export const refusedBusy: Refused = { ...refused, refusal: "busy" };

/** The same, since the program failed. */
export const refusedByBug: Refused = { ...refused, refusal: "bug" };

/** The command line on the person's computer asks to act as them. */
export const commandLine: CommandLine = {
  kind: "command-line",
  organisation: "quillmoor",
  code: "7K2M-9QXD",
  signIn: done,
};
