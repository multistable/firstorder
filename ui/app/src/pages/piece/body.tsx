// SPDX-License-Identifier: Apache-2.0
// What stands under the bar of a piece's page: at a desk in two columns, on a phone in one. While an agent
// is at work on the piece, it is laid out as one screen.
import type { CSSProperties, ReactElement } from "react";

import { Closing, Waits } from "./ask.tsx";
import { Brief } from "./brief.tsx";
import type { Drawn } from "./drawn.ts";
import { PieceFacts } from "./facts.tsx";
import { Head } from "./head.tsx";
import { Work } from "./work.tsx";
import { OneScreen } from "./working/screen.tsx";

/** The work's column at a desk, two of the grid's three. */
const WIDE: CSSProperties = { gridColumn: "span 2" };

/** The body of the page. */
export function Body(drawn: Drawn): ReactElement {
  const { port, width, holding } = drawn;
  const parts = { port, width, holding };
  if (port.piece.standing.kind === "working") {
    return <OneScreen {...parts} />;
  }
  return width === "desk" ? (
    <>
      <Head {...parts} />
      <div className="grid">
        <div className="col" style={WIDE}>
          <Waits {...parts} />
          <Closing {...parts} />
          <Brief {...parts} />
          <Work {...parts} />
        </div>
        <aside className="col">
          <PieceFacts {...parts} />
        </aside>
      </div>
    </>
  ) : (
    <>
      <Head {...parts} />
      <Waits {...parts} />
      <Closing {...parts} />
      <Brief {...parts} />
      <PieceFacts {...parts} />
      <Work {...parts} />
    </>
  );
}
