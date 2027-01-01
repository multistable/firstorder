// SPDX-License-Identifier: Apache-2.0
// The page of a piece as a test draws it: from a port, at one width, with what the page holds given.
import type { Width } from "firstorder-kit/text";
import type { ReactElement } from "react";

import { Body } from "../../src/pages/piece/body.tsx";
import { type ActPlace, AT_FIRST, type Held, waits } from "../../src/pages/piece/drawn.ts";
import type { PiecePort } from "../../src/pages/piece/port.ts";
import { Frame } from "../../src/shell/frame.tsx";
import type { Holding } from "../../src/shell/holding.tsx";
import { kept, type Last, LIGHT, unchanged } from "./page.tsx";

/** What a page holds, which nothing changes, as its last act stands. */
export function still(
  held: Partial<Held> = {},
  last: Last<ActPlace> = {},
): Holding<Held, ActPlace> {
  return unchanged({ ...AT_FIRST, ...held }, last);
}

/** Returns the page in its frame, in the light theme where none is given. */
export function framed(
  port: PiecePort,
  width: Width,
  holding: Holding<Held, ActPlace> = still(),
  fits: typeof LIGHT = LIGHT,
): ReactElement {
  return (
    <Frame port={port} fit={fits[width]} at="projects" lit={waits(port.piece.standing)}>
      <Body port={port} width={width} holding={holding} />
    </Frame>
  );
}

/** A port that keeps the calls made of it, each as the act's name and what it was given. */
export interface Recorded {
  readonly port: PiecePort;
  readonly calls: unknown[][];
}

/** Returns a port whose every act is kept, and is done. */
export function recorded(port: PiecePort): Recorded {
  const { acts, calls } = kept(port.acts);
  return { port: { ...port, acts }, calls };
}
