// SPDX-License-Identifier: Apache-2.0
// The page of a piece, drawn from its port alone.
import { Refusal } from "firstorder-kit/refusal";
import { Paragraph, type Width } from "firstorder-kit/text";
import { type ReactElement, type ReactNode, useState } from "react";

import { useFit } from "../../shell/fit.ts";
import { Frame } from "../../shell/frame.tsx";
import { type Holding, isAway, useHolding } from "../../shell/holding.tsx";
import { offered } from "./acts/head.tsx";
import { Body } from "./body.tsx";
import { type ActPlace, type Held, opening, rowsOf, waits } from "./drawn.ts";
import type { NoPiece, PiecePort } from "./port.ts";

/** What stands under the bar without a piece: the server's own refusal of it; or that it is read, which the line under the bar says otherwise where the server was out of reach from the first. */
export function Without({ port }: { readonly port: NoPiece }): ReactNode {
  const { refused } = port;
  if (refused !== undefined) {
    return (
      <div role="alert">
        <Refusal refused={refused} />
      </div>
    );
  }
  return isAway(port) ? null : <Paragraph quiet>Reading</Paragraph>;
}

/** Holds what the page of a piece holds, from what it holds at first. What its reader opened is shut for good as soon as the port gives no act that it holds, as the second step of Close once somebody else closed the piece: nothing opens again without a press, nor takes the focus. */
export function useHeld(
  port: PiecePort | NoPiece,
  width: Width,
  first: Held,
): Holding<Held, ActPlace> {
  const comments = port.piece === undefined ? undefined : port.comments;
  const holding = useHolding<Held, ActPlace>(first, () => rowsOf(port), comments);
  const { held, change } = holding;
  if (held.closing && (port.piece === undefined || port.acts.close === undefined)) {
    change({ closing: false });
  }
  if (held.menu && (port.piece === undefined || offered({ port, width, holding }).length === 0)) {
    change({ menu: false });
  }
  return holding;
}

/** The page of a piece, or what stands in its place where there is none to draw. */
export function PiecePage({ port }: { readonly port: PiecePort | NoPiece }): ReactElement {
  const fit = useFit();
  const [first] = useState(opening);
  const holding = useHeld(port, fit.width, first);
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
