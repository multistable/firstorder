// SPDX-License-Identifier: Apache-2.0
// The page of a piece as the app draws it at its address, kept right for as long as it stands open: one page
// for each reader that it has meanwhile.
import type { ReactElement } from "react";

import { askIn } from "../../../shell/addresses.ts";
import { Again, ForEachReader } from "../../../shell/server/again.ts";
import { sender } from "../../../shell/server/calls.ts";
import { leave } from "../../sign-in/adapter/came.ts";
import { PiecePage } from "../piece.tsx";
import { type Facts, pieceOf } from "./adapter.ts";

/** Returns what reads a piece for one reader after the other, each time opened at the ask that the page's address names, and calls `another` once it finds that the page has another reader. Each has one sender, by which an act is done once the page shows what it wrote. */
export function readBy(piece: string): (another: () => void) => Again<Facts> {
  return (another) => {
    const at = { piece, ask: askIn(location.hash) };
    const send = sender((line) => again.holds(line));
    const { first, calls } = pieceOf({ url: location.origin }, at, send, leave);
    const again = new Again({ ...calls, another }, first);
    return again;
  };
}

/** Returns the page of a piece, by its key, for whoever is signed in. */
export function pieceHere(piece: string): ReactElement {
  return <ForEachReader reads={readBy(piece)} page={PiecePage} />;
}
