// SPDX-License-Identifier: Apache-2.0
// The lamp of an agent at work, and when it is lit. It says one thing: that whoever runs the agent was
// heard of less than two minutes ago. It reads no clock, since the reader's may be wrong: both instants
// that it is judged by come from outside.
import type { ReactElement } from "react";

import { Mark } from "../state/index.ts";

/** How long the lamp stays lit after the agent was heard of, in milliseconds. */
const LIT_FOR = 120_000;

/** When an agent was last heard of, where it was, and the instant to judge that by, both of one clock: the server's. */
export interface Heard {
  readonly heard: string | undefined;
  readonly now: string;
}

/** Returns whether an agent's lamp is lit: whether it was heard of less than two minutes before now. */
export function isLit({ heard, now }: Heard): boolean {
  return heard !== undefined && Date.parse(now) - Date.parse(heard) < LIT_FOR;
}

/** The lamp, lit: the working mark, half lit, blue and steady (DS-AGENT-002). One that is out is not drawn, since a mark stands only where an agent is at work (DS-STATE-001). */
export function Lamp(): ReactElement {
  return <Mark shape="half-lit" tone="running" size="small" />;
}
