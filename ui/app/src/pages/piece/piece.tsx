// SPDX-License-Identifier: Apache-2.0
// The page of a piece, drawn from its port alone.
import { Refusal } from "firstorder-kit/refusal";
import { Paragraph } from "firstorder-kit/text";
import { type ReactElement, type ReactNode, useState } from "react";

import { useFit } from "../../shell/fit.ts";
import { Frame } from "../../shell/frame.tsx";
import { useHolding } from "../../shell/holding.tsx";
import { Body } from "./body.tsx";
import { type ActPlace, type Held, opening, waits } from "./drawn.ts";
import type { NoPiece, PiecePort } from "./port.ts";

/** What stands under the bar without a piece: the server's own refusal of it; or that it is read, which the line under the bar says otherwise where the server was out of reach from the first. */
export function Without({ port: { refused, inForce } }: { readonly port: NoPiece }): ReactNode {
  if (refused !== undefined) {
    return (
      <div role="alert">
        <Refusal refused={refused} />
      </div>
    );
  }
  return inForce?.kind === "out-of-reach" ? null : <Paragraph quiet>Reading</Paragraph>;
}

/** The page of a piece, or what stands in its place where there is none to draw. */
export function PiecePage({ port }: { readonly port: PiecePort | NoPiece }): ReactElement {
  const fit = useFit();
  const [first] = useState(opening);
  const holding = useHolding<Held, ActPlace>(first);
  return (
    <Frame port={port} fit={fit} at="projects" lit={port.piece !== undefined && waits(port.piece)}>
      {port.piece === undefined ? (
        <Without port={port} />
      ) : (
        <Body port={port} width={fit.width} holding={holding} />
      )}
    </Frame>
  );
}
