// SPDX-License-Identifier: Apache-2.0
// The page of a piece, drawn from its port alone.
import type { ReactElement } from "react";

import { useFit } from "../../shell/fit.ts";
import { Frame } from "../../shell/frame.tsx";
import { useHolding } from "../../shell/holding.tsx";
import { Body } from "./body.tsx";
import { type ActPlace, AT_FIRST, type Held, waits } from "./drawn.ts";
import type { PiecePort } from "./port.ts";

/** The page of a piece. */
export function PiecePage({ port }: { readonly port: PiecePort }): ReactElement {
  const fit = useFit();
  const holding = useHolding<Held, ActPlace>(AT_FIRST);
  return (
    <Frame port={port} fit={fit} at="projects" lit={waits(port.piece.standing)}>
      <Body port={port} width={fit.width} holding={holding} />
    </Frame>
  );
}
