// SPDX-License-Identifier: Apache-2.0
// The page of a piece as a test draws it: from a port, at one width, with what the page holds given.
import type { Width } from "firstorder-kit/text";
import type { ReactElement } from "react";

import { Body } from "../../src/pages/piece/body.tsx";
import { type ActPlace, AT_FIRST, type Held, waits } from "../../src/pages/piece/drawn.ts";
import type { Acts, PiecePort } from "../../src/pages/piece/port.ts";
import type { Fit } from "../../src/shell/fit.ts";
import { Frame } from "../../src/shell/frame.tsx";
import type { Holding } from "../../src/shell/holding.tsx";

/** How the page fits its window at each width, in the light theme. */
const LIGHT: Readonly<Record<Width, Fit>> = {
  desk: { width: "desk", theme: "light" },
  phone: { width: "phone", theme: "light" },
};

/** Changes nothing: a page that is only drawn takes no act. */
function none(): void {
  // no test presses what it draws so
}

/** What a page holds, which nothing changes, and a refusal where one is given. */
export function still(
  held: Partial<Held> = {},
  refusal?: Holding<Held, ActPlace>["refusal"],
): Holding<Held, ActPlace> {
  return { held: { ...AT_FIRST, ...held }, refusal, change: none, take: none };
}

/** Returns the page in its frame, in the light theme. */
export function framed(
  port: PiecePort,
  width: Width,
  holding: Holding<Held, ActPlace> = still(),
): ReactElement {
  return (
    <Frame port={port} fit={LIGHT[width]} at="projects" lit={waits(port.piece.standing)}>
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
  const calls: unknown[][] = [];
  const acts = Object.fromEntries(
    Object.keys(port.acts).map((name) => [
      name,
      (...given: unknown[]) => {
        calls.push([name, ...given]);
        return Promise.resolve("done");
      },
    ]),
  );
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- it has each act of the port by its name
  return { port: { ...port, acts: acts as unknown as Acts }, calls };
}
