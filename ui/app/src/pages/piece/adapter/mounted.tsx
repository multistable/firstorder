// SPDX-License-Identifier: Apache-2.0
// The page of a piece as the app draws it at its address, kept right for as long as it stands open: one page
// for each reader that it has meanwhile, as Overview. It is to be read, and gives no act yet.
import { type ReactElement, useReducer, useState } from "react";

import { askIn } from "../../../shell/addresses.ts";
import { Again, useAgain } from "../../../shell/again.ts";
import { signInAt } from "../../sign-in/adapter/came.ts";
import { PiecePage } from "../piece.tsx";
import { type Facts, pieceOf } from "./adapter.ts";

/** Brings whoever is signed in no more to the sign-in, for the organisation whose page this was. The page is left behind, and Back does not open it. */
function leave(organisation: string | undefined): void {
  location.replace(signInAt(organisation));
}

/** Returns what reads a piece for one reader, opened at the ask that the page's address names, and calls `another` once it finds that the page has another reader. */
function readBy(piece: string, another: () => void): Again<Facts> {
  const at = { piece, ask: askIn(location.hash) };
  const { first, calls } = pieceOf({ url: location.origin }, at, leave);
  return new Again({ ...calls, another }, first);
}

/** The page of one reader, with what was last read of it. */
function Open({
  piece,
  another,
}: {
  readonly piece: string;
  readonly another: () => void;
}): ReactElement {
  const [again] = useState(() => readBy(piece, another));
  const port = useAgain(again);
  return <PiecePage port={port} />;
}

/** The page of whoever is signed in. Once that is another than it was, a new page stands in its place, which has nothing of the last. */
function Piece({ piece }: { readonly piece: string }): ReactElement {
  const [reader, another] = useReducer((before: number) => before + 1, 1);
  return <Open key={reader} piece={piece} another={another} />;
}

/** Returns the page of a piece, by its key, for whoever is signed in. */
export function pieceHere(piece: string): ReactElement {
  return <Piece piece={piece} />;
}
