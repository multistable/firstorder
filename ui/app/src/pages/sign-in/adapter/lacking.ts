// SPDX-License-Identifier: Apache-2.0
// What the signed boards of sign-in draw and the server answers at no address. The page stands without
// each: it says no word of who invited the person, and is in its fifth state for nobody. So the page is
// built, and the app gives nothing for both. A field goes with the change that answers it.
import type { CommandLine, Invited } from "../port.ts";

/** What the adapter cannot read, nor ask for: nothing, until the server answers it. */
export interface Lacking {
  /**
   * Who invited the person, and as what. It would be given by an address that answers whoever holds an
   * invitation's code, since the person is known by nothing else yet. The link says neither: anybody can
   * write a link.
   */
  readonly invited: Invited | undefined;
  /**
   * What a command line that asks to act as the person shows them, and the press by which the browser goes
   * on for it. Both come with the command `login`, which is not there yet: the code is made of what that
   * command sends, by a rule of its own, and the press says two things more to the server than an
   * organisation.
   */
  readonly commandLine: Pick<CommandLine, "code" | "signIn"> | undefined;
}

/** What the app has of it today. */
export const NOTHING: Lacking = { invited: undefined, commandLine: undefined };
