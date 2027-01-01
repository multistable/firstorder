// SPDX-License-Identifier: Apache-2.0
// Overview, drawn from its port alone.
import type { ReactElement } from "react";

import { useFit } from "../../shell/fit.ts";
import { Frame } from "../../shell/frame.tsx";
import { useHolding } from "../../shell/holding.tsx";
import { Body } from "./body.tsx";
import { type ActPlace, AT_FIRST, type Held, rowsOf, waits } from "./drawn.ts";
import type { OverviewPort } from "./port.ts";

/** Overview, which `holds` what a state of the check opens on it before anyone presses. */
export function OverviewPage({
  port,
  holds = AT_FIRST,
}: {
  readonly port: OverviewPort;
  readonly holds?: Held;
}): ReactElement {
  const fit = useFit();
  const holding = useHolding<Held, ActPlace>(holds, (held) => rowsOf(port, held));
  return (
    <Frame port={port} fit={fit} at="overview" lit={waits(port)}>
      <Body port={port} width={fit.width} holding={holding} />
    </Frame>
  );
}
