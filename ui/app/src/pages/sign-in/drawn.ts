// SPDX-License-Identifier: Apache-2.0
// What each part of sign-in is drawn from: the port as it stands, the page's width and what the page holds.
import type { Width } from "firstorder-kit/text";

import type { Holding } from "../../shell/holding.tsx";
import type { SignInPort } from "./port.ts";

/** A part takes the size of its buttons at each width with the rest of what it is drawn from. */
export { BUTTONS } from "../../shell/fit.ts";

/** What the page holds: the organisation that is written in its one field. */
export interface Held {
  readonly name: string;
}

/** What the page holds at first. */
export const AT_FIRST: Held = { name: "" };

/** Where on the page an act is taken: under its one row of presses. */
export type ActPlace = "presses";

/** What a part of the page is drawn from, where the page stands in the way given. */
export interface Drawn<Stands = SignInPort> {
  readonly port: Stands;
  readonly width: Width;
  readonly holding: Holding<Held, ActPlace>;
}
