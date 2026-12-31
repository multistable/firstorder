// SPDX-License-Identifier: Apache-2.0
// Sign-in in each state that a signed board draws, for the check `screens`.
import type { State } from "../../states/state.ts";
import { choosing, commandLine, firstSignIn, refused, signedOut } from "./invented.ts";
import { SignInPage } from "./sign-in.tsx";

/** Every state of the page, each with its board. */
export const states: readonly State[] = [
  {
    name: "sign-in/signed-out",
    board: "sign-in-10-signed-out",
    draw: () => <SignInPage port={signedOut} />,
  },
  {
    name: "sign-in/first-sign-in",
    board: "sign-in-12-first-sign-in",
    draw: () => <SignInPage port={firstSignIn} />,
  },
  {
    name: "sign-in/choosing",
    board: "sign-in-14-choosing",
    draw: () => <SignInPage port={choosing} />,
  },
  {
    name: "sign-in/refused",
    board: "sign-in-16-refused",
    draw: () => <SignInPage port={refused} />,
  },
  {
    name: "sign-in/command-line",
    board: "sign-in-18-command-line",
    draw: () => <SignInPage port={commandLine} />,
  },
];
