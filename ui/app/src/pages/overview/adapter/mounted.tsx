// SPDX-License-Identifier: Apache-2.0
// Overview as the app draws it at its address, kept right for as long as it stands open.
import type { ReactElement } from "react";

import { Again, useAgain } from "../../../shell/again.ts";
import { sender } from "../../../shell/calls.ts";
import { signInAt } from "../../sign-in/adapter/came.ts";
import { OverviewPage } from "../overview.tsx";
import { type Facts, overviewOf } from "./adapter.ts";

/** Brings whoever is signed in no more to the sign-in, for the organisation whose page this was. The page is left behind, and Back does not open it. */
function leave(organisation: string | undefined): void {
  location.replace(signInAt(organisation));
}

/** The page, with what was last read of it. */
function Open({ again }: { readonly again: Again<Facts> }): ReactElement {
  const port = useAgain(again);
  return <OverviewPage port={port} />;
}

/** Returns the page for whoever is signed in. It has one sender, by which an act is done once the page shows what it wrote. */
export function overviewHere(): ReactElement {
  const send = sender((line) => again.holds(line));
  const { first, calls } = overviewOf({ url: location.origin }, send, leave);
  const again = new Again(calls, first);
  return <Open again={again} />;
}
