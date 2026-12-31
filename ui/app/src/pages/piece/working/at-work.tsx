// SPDX-License-Identifier: Apache-2.0
// How an agent at work stands, under the title of its piece.
import { Checklist, Underway } from "firstorder-kit/live";
import type { ReactElement } from "react";

import type { PiecePort, Standing } from "../port.ts";
import { heardOf, saysOf } from "./now.ts";

/** Opens nothing: the port says how much of a checklist is done, and no signed board of this repository draws its steps. */
function stay(): void {
  // what shows them comes with the board that draws them
}

/** What the page says of an agent at work: its lamp where that is lit, how its turn stands, and how much of its checklist is done. */
export function AtWork({
  standing: { turn, checklist },
  port,
}: {
  readonly standing: Extract<Standing, { readonly kind: "working" }>;
  readonly port: PiecePort;
}): ReactElement {
  const { heard, now } = heardOf(turn);
  return (
    <Underway heard={heard} now={now} says={saysOf(turn, port.piece.activity, port)}>
      {checklist === undefined ? null : (
        <Checklist done={checklist.done} all={checklist.all} onPress={stay} />
      )}
    </Underway>
  );
}
