// SPDX-License-Identifier: Apache-2.0
// The page of a piece as a test draws it: from a port, at one width, with what the page holds given.
import type { ReactElement } from "react";

import { Body } from "../../src/pages/piece/body.tsx";
import {
  type ActPlace,
  AT_FIRST,
  type Drawn,
  type Held,
  waits,
} from "../../src/pages/piece/drawn.ts";
import { useHeld, Without } from "../../src/pages/piece/piece.tsx";
import type { Acts, NoPiece, PiecePort } from "../../src/pages/piece/port.ts";
import { Frame } from "../../src/shell/frame.tsx";
import type { Holding } from "../../src/shell/holding.tsx";
import { type Running, running } from "./hook.ts";
import { kept, type Last, LIGHT, unchanged } from "./page.tsx";
import { type Takes, taking } from "./presses.ts";

/** What a page holds, which nothing changes, as its last act stands. */
export function still(
  held: Partial<Held> = {},
  last: Last<ActPlace> = {},
): Holding<Held, ActPlace> {
  return unchanged({ ...AT_FIRST, ...held }, last);
}

/** Returns a port whose reader may not take these acts. */
export function without(port: PiecePort, ...acts: readonly (keyof Acts)[]): PiecePort {
  const off = Object.fromEntries(acts.map((act) => [act, false]));
  return { ...port, may: { role: "member", holds: { ...port.may.holds, ...off } } };
}

/** Returns the page in its frame, in the light theme where none is given. */
export function framed(
  port: PiecePort,
  width: Drawn["width"],
  holding: Holding<Held, ActPlace> = still(),
  fits: typeof LIGHT = LIGHT,
): ReactElement {
  return (
    <Frame port={port} fit={fits[width]} at="projects" lit={waits(port.piece)}>
      <Body port={port} width={width} holding={holding} />
    </Frame>
  );
}

/** Returns, of the rows of a page or of a board, the one that holds the acts of its head; or nothing where it has none. */
export function headActs(rows: readonly (readonly string[])[]): readonly string[] {
  return rows.find(([first = ""]) => first.includes("flex: none")) ?? [];
}

/** Returns the page at a desk as it stands, where it holds this at first. It is the page itself but for its frame, which needs the window of a browser. */
export function useDesk(port: PiecePort | NoPiece, first: Held = AT_FIRST): ReactElement {
  const holding = useHeld(port, "desk", first);
  return port.piece === undefined ? (
    <Without port={port} />
  ) : (
    <Body port={port} width="desk" holding={holding} />
  );
}

/** Opens the page at a desk as React runs it, where it holds this at first, and returns the page as it stands, what gives it its next port, and what takes its presses. */
export async function open(
  port: PiecePort,
  first?: Held,
): Promise<Running<PiecePort, ReactElement> & { readonly takes: Takes }> {
  const page = await running((given) => useDesk(given, first), port);
  return { ...page, takes: taking(page.now) };
}

/** The refusal of an answer that came too late: the card moved on since it was read. */
export const LATE = {
  message: "The ask is settled already.",
  code: "already_settled",
  class: "conflict",
  retryable: false,
};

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
