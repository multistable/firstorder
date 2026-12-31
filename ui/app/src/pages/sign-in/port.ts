// SPDX-License-Identifier: Apache-2.0
// What sign-in draws and may do: its port, whatever stands behind it. Nobody has signed in where it is
// drawn, so it has no frame, names no reader, and says an organisation by its id alone.
import type { Done } from "../../shell/port.ts";

/** How the page stands: one of five ways, each with the facts and the acts that it alone has. */
export type SignInPort = SignedOut | FirstSignIn | Choosing | Refused | CommandLine;

/** Nobody is signed in here, and the organisation is known. */
export interface SignedOut {
  readonly kind: "signed-out";
  readonly organisation: string;
  /** Has the browser go to where people sign in. */
  readonly signIn: () => Done;
  /** The address at which another organisation is chosen. */
  readonly another: string;
}

/** Somebody comes in by an invitation, for the first time. */
export interface FirstSignIn {
  readonly kind: "first-sign-in";
  readonly organisation: string;
  /** Who invited them, and as what; nothing where that is not known, and the page then says no word of it. */
  readonly invited: Invited | undefined;
  /** Shows the invitation's code, and has the browser go to where people sign in. */
  readonly join: () => Done;
}

/** Who invited a person, by their name, and as what, as a sentence says it: "an engineer". */
export interface Invited {
  readonly by: string;
  readonly as: string;
}

/** No organisation is known, so the person says which one. */
export interface Choosing {
  readonly kind: "choosing";
  /** Has the browser go to where people sign in, for the organisation as it was written. */
  readonly goOn: (organisation: string) => Done;
  /** Goes back to where the person came from. Left out where they came from nowhere. */
  readonly cancel?: () => Done;
}

/** Whoever tried to sign in was not signed in. */
export interface Refused {
  readonly kind: "refused";
  readonly refusal: Refusal;
  /** The organisation that they tried; nothing where what they gave was no organisation's id. */
  readonly organisation: string | undefined;
  /** The address at which they start again. */
  readonly back: string;
}

/** Why nobody was signed in, by the code of the server's refusal. */
export type Refusal = "not_signed_in" | "away" | "busy" | "bug";

/** The command line asks to act as the person, and shows them a code to compare. */
export interface CommandLine {
  readonly kind: "command-line";
  readonly organisation: string;
  readonly code: string;
  /** Has the browser go to where people sign in, for the command line that asked. */
  readonly signIn: () => Done;
}
