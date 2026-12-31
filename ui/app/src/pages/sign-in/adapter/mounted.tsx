// SPDX-License-Identifier: Apache-2.0
// Sign-in as the app draws it at its address.
import type { ReactElement } from "react";

import { SignInPage } from "../sign-in.tsx";
import { signInOf } from "./adapter.ts";
import { came } from "./came.ts";
import { NOTHING } from "./lacking.ts";

/** Opens the page anew. */
function openAnew(): void {
  location.reload();
}

/**
 * Reads how the person came, and returns the page for them. An invitation's link that is opened where the
 * page stands already changes what stands after `#` alone, for which a browser opens nothing: the page is
 * then opened anew, so that it reads the code, and takes it out of the address, as it does at first.
 */
export function signInHere(): ReactElement {
  const how = came();
  addEventListener("hashchange", openAnew);
  return <SignInPage port={signInOf({ url: location.origin }, how, NOTHING)} />;
}
