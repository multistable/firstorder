// SPDX-License-Identifier: Apache-2.0
// What stands under the bar of a piece's page: at a desk in two columns, on a phone in one.
import { LinkPress } from "firstorder-kit/action";
import { Paragraph } from "firstorder-kit/text";
import type { CSSProperties, ReactElement } from "react";

import { turns } from "../../shell/holding.tsx";
import { Closing, Waits } from "./ask.tsx";
import type { Drawn } from "./drawn.ts";
import { PieceFacts } from "./facts.tsx";
import { Head } from "./head.tsx";
import { Work } from "./work.tsx";

/** The work's column at a desk, two of the grid's three. */
const WIDE: CSSProperties = { gridColumn: "span 2" };

/** The brief: whole while it waits to be accepted or once it is unfolded, and otherwise how it opens, with the press that unfolds it. */
function Brief({ port, holding }: Drawn): ReactElement {
  const { brief, standing } = port.piece;
  if (brief.rest === undefined || standing.kind === "brief" || holding.held.brief) {
    const whole = brief.rest === undefined ? brief.opens : `${brief.opens} ${brief.rest}`;
    return <Paragraph id="brief">{whole}</Paragraph>;
  }
  return (
    <Paragraph>
      {brief.opens}{" "}
      <LinkPress text="shut" onPress={turns(holding, { brief: true })}>
        more
      </LinkPress>
    </Paragraph>
  );
}

/** The body of the page. */
export function Body(drawn: Drawn): ReactElement {
  const { port, size, holding } = drawn;
  const parts = { port, size, holding };
  return size === "desk" ? (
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
