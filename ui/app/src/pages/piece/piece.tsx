// SPDX-License-Identifier: Apache-2.0
// The page of a piece, drawn from its port alone.
import { Refusal } from "firstorder-kit/refusal";
import { Paragraph, type Width } from "firstorder-kit/text";
import { type ReactElement, type ReactNode, useState } from "react";

import { useFit } from "../../shell/fit.ts";
import { Frame } from "../../shell/frame.tsx";
import { type Holding, isAway, useHolding } from "../../shell/holding.tsx";
import { isGiven, offered } from "./acts/head.tsx";
import { Body } from "./body.tsx";
import { type ActPlace, type Drawn, type Held, opening, rowsOf, waits } from "./drawn.ts";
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

/** Returns whether a piece is owed still what an act was to give at a place: the answer there, while its ask is open; and the yes, wherever it was given, while the piece has none. */
function isOwed({ owed = [] }: PiecePort, at: ActPlace, act: string): boolean {
  return (at !== "head" && owed.includes(at)) || (act === "accept" && owed.includes("head"));
}

/** Takes away the refusal of each act that no answer came to, where the piece takes that act no more and is not owed what it was to give: it was written, or is moot. A refusal with no key is the server's no, and stays; and a comment's words are done by the reading that shows them. */
function forgets(drawn: Drawn): void {
  const { port, holding } = drawn;
  for (const [at, { act, refused }] of holding.refusal) {
    const isLost = refused.key !== undefined && port.comments?.includes(refused.key) !== true;
    if (isLost && !isGiven(drawn, at, act) && !isOwed(port, at, act)) {
      holding.change({}, at);
    }
  }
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
  if (port.piece !== undefined) {
    forgets({ port, width, holding });
  }
  return holding;
}

/** The page of a piece, or what stands in its place where there is none to draw. It `holds` what a state of the check opens on it before anyone presses. */
export function PiecePage({
  port,
  holds,
}: {
  readonly port: PiecePort | NoPiece;
  readonly holds?: Held;
}): ReactElement {
  const fit = useFit();
  const [first] = useState(() => holds ?? opening());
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
