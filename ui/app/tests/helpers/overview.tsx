// SPDX-License-Identifier: Apache-2.0
// Overview as a test draws it: from a port, at one width, with what the page holds given.
import type { Width } from "firstorder-kit/text";
import type { ReactElement } from "react";

import { Body } from "../../src/pages/overview/body.tsx";
import { type ActPlace, AT_FIRST, type Held, waits } from "../../src/pages/overview/drawn.ts";
import type { OverviewPort } from "../../src/pages/overview/port.ts";
import { Frame } from "../../src/shell/frame.tsx";
import type { Holding } from "../../src/shell/holding.tsx";
import { LIGHT, unchanged } from "./page.tsx";

/** What the page holds, which nothing changes, and a refusal where one is given. */
export function still(
  held: Held = AT_FIRST,
  refusal?: Holding<Held, ActPlace>["refusal"],
): Holding<Held, ActPlace> {
  return unchanged(held, refusal);
}

/** Returns the page in its frame, in the light theme. */
export function framed(
  port: OverviewPort,
  width: Width,
  holding: Holding<Held, ActPlace> = still(),
): ReactElement {
  return (
    <Frame port={port} fit={LIGHT[width]} at="overview" lit={waits(port)}>
      <Body port={port} width={width} holding={holding} />
    </Frame>
  );
}
