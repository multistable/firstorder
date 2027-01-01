// SPDX-License-Identifier: Apache-2.0
// Overview as the app draws it at its address, kept right for as long as it stands open: one page for each
// reader that it has meanwhile, since another person may sign in beside it.
import { type ReactElement, useReducer, useState } from "react";

import { Again, useAgain } from "../../../shell/again.ts";
import { sender } from "../../../shell/calls.ts";
import { signInAt } from "../../sign-in/adapter/came.ts";
import { OverviewPage } from "../overview.tsx";
import { type Facts, overviewOf } from "./adapter.ts";

/** Brings whoever is signed in no more to the sign-in, for the organisation whose page this was. The page is left behind, and Back does not open it. */
function leave(organisation: string | undefined): void {
  location.replace(signInAt(organisation));
}

/** Returns what reads the page for one reader, and calls `another` once it finds that the page has another. It has one sender, by which an act is done once the page shows what it wrote. */
function readBy(another: () => void): Again<Facts> {
  const send = sender((line) => again.holds(line));
  const { first, calls } = overviewOf({ url: location.origin }, send, leave);
  const again = new Again({ ...calls, another }, first);
  return again;
}

/** The page of one reader, with what was last read of it. */
function Open({ another }: { readonly another: () => void }): ReactElement {
  const [again] = useState(() => readBy(another));
  const port = useAgain(again);
  return <OverviewPage port={port} />;
}

/** The page of whoever is signed in. Once that is another than it was, a new page stands in its place, which has nothing of the last: what waited for a reading, what was refused, each key that was kept, and the focus. */
function Overview(): ReactElement {
  const [reader, another] = useReducer((before: number) => before + 1, 1);
  return <Open key={reader} another={another} />;
}

/** Returns the page for whoever is signed in. */
export function overviewHere(): ReactElement {
  return <Overview />;
}
