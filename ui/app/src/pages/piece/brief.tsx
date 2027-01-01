// SPDX-License-Identifier: Apache-2.0
// The brief of a piece, as its page draws it.
import { LinkPress } from "firstorder-kit/action";
import { Paragraph } from "firstorder-kit/text";
import type { ReactElement } from "react";

import { turns } from "../../shell/holding.tsx";
import { withKeys } from "../../shell/keys.ts";
import { askOf, type Drawn } from "./drawn.ts";

/** The brief: whole, a paragraph each, while it waits to be accepted or once it is unfolded; and otherwise how it opens, with the press that unfolds it. */
export function Brief({ port, holding }: Drawn): ReactElement {
  const { brief } = port.piece;
  const { brief: unfolded } = holding.held;
  if (brief.rest.length === 0 || askOf(port.piece)?.kind === "brief" || unfolded) {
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
