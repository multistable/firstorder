// SPDX-License-Identifier: Apache-2.0
// Overview as the app draws it at its address, kept right for as long as it stands open: one page for each
// reader that it has meanwhile, since another person may sign in beside it.
import type { ReactElement } from "react";

import { Again, ForEachReader } from "../../../shell/server/again.ts";
import { sender } from "../../../shell/server/calls.ts";
import { leave } from "../../sign-in/adapter/came.ts";
import { OverviewPage } from "../overview.tsx";
import { type Facts, overviewOf } from "./adapter.ts";

/** Returns what reads the page for one reader, and calls `another` once it finds that the page has another. It has one sender, by which an act is done once the page shows what it wrote. */
function readBy(another: () => void): Again<Facts> {
  const send = sender((line) => again.holds(line));
  const { first, calls } = overviewOf({ url: location.origin }, send, leave);
  const again = new Again({ ...calls, another }, first);
  return again;
}

/** Returns the page for whoever is signed in. */
export function overviewHere(): ReactElement {
  return <ForEachReader reads={readBy} page={OverviewPage} />;
}
