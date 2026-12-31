// SPDX-License-Identifier: Apache-2.0
// Sign-in in each state that a signed board draws, for the check `screens`.
import type { State } from "../../states/state.ts";
import {
  choosing,
  commandLine,
  firstSignIn,
  refused,
  refusedAway,
  refusedBusy,
  refusedByBug,
  signedOut,
} from "./invented.ts";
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
    name: "sign-in/refused-away",
    board: "sign-in-20-away",
    draw: () => <SignInPage port={refusedAway} />,
  },
  {
    name: "sign-in/refused-busy",
    board: "sign-in-22-busy",
    draw: () => <SignInPage port={refusedBusy} />,
  },
  {
    name: "sign-in/refused-by-bug",
    board: "sign-in-24-bug",
    draw: () => <SignInPage port={refusedByBug} />,
  },
  {
    name: "sign-in/command-line",
    board: "sign-in-18-command-line",
    draw: () => <SignInPage port={commandLine} />,
  },
];
