// SPDX-License-Identifier: Apache-2.0
// The page of a piece: its brief, its work and what it waits on.
import type { Built } from "../../shell/page.ts";
import { pieceHere } from "./adapter/mounted.tsx";

/** The page. Its address holds the piece's key. */
export const piece: Built = { kind: "built", draw: ({ piece: key = "" }) => pieceHere(key) };
