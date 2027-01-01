// SPDX-License-Identifier: Apache-2.0
// What each part of Overview is drawn from: the port, the page's width and what the page holds.
import type { Width } from "firstorder-kit/text";

import type { Holding } from "../../shell/holding.tsx";
import type { Asked, OverviewPort } from "./port.ts";

/** A part takes the size of its buttons at each width with the rest of what it is drawn from. */
export { BUTTONS } from "../../shell/fit.ts";

/** What the page holds: how much of what waits it draws. */
export interface Held {
  /** Whether every ask is drawn, and not the first of them alone. */
  readonly all: boolean;
  /** The first ask that a press of the reader's brought in, which takes the focus. */
  readonly brought: Asked["ask"] | undefined;
  /** The asks that stood round the one that the reader answered last, the nearest first, those after it before those ahead of it: once it is gone, the first of them that is still there takes the focus that it had. */
  readonly next?: readonly Asked["ask"][];
}

/** What the page holds at first. */
export const AT_FIRST: Held = { all: false, brought: undefined };

/** Where on the page an act is taken: at the ask that it answers. */
export type ActPlace = Asked["ask"];

/** What each part of the page is drawn from. */
export interface Drawn {
  readonly port: OverviewPort;
  readonly width: Width;
  readonly holding: Holding<Held, ActPlace>;
}

/** Returns whether something waits for the reader, whether the page has its words or not. */
export function waits({ stands }: OverviewPort): boolean {
  return stands.kind === "today" && (stands.asks.length > 0 || stands.unsaid === true);
}

/** Returns whether the server is out of reach. */
export function isAway({ inForce }: OverviewPort): boolean {
  return inForce?.kind === "out-of-reach";
}
