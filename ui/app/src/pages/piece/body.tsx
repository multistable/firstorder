// SPDX-License-Identifier: Apache-2.0
// What stands under the bar of a piece's page: at a desk in two columns, on a phone in one.
import { LinkPress } from "firstorder-kit/action";
import { Paragraph } from "firstorder-kit/text";
import type { CSSProperties, ReactElement } from "react";

import { turns } from "../../shell/holding.tsx";
import { withKeys } from "../../shell/keys.ts";
import { Closing, Waits } from "./ask.tsx";
import type { Drawn } from "./drawn.ts";
import { PieceFacts } from "./facts.tsx";
import { Head } from "./head.tsx";
import { Work } from "./work.tsx";

/** The work's column at a desk, two of the grid's three. */
const WIDE: CSSProperties = { gridColumn: "span 2" };

/** The brief: whole, a paragraph each, while it waits to be accepted or once it is unfolded; and otherwise how it opens, with the press that unfolds it. */
function Brief({ port, holding }: Drawn): ReactElement {
  const { brief, standing } = port.piece;
  const { brief: unfolded } = holding.held;
  if (brief.rest.length === 0 || standing.kind === "brief" || unfolded) {
    return (
      <>
        <Paragraph id="brief">{brief.opens}</Paragraph>
        {withKeys(brief.rest).map(([key, says], at) => (
          <Paragraph key={key} broughtIn={unfolded && at === 0}>
            {says}
          </Paragraph>
        ))}
      </>
    );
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
  const { port, width, holding } = drawn;
  const parts = { port, width, holding };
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
