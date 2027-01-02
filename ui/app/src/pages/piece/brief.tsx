// SPDX-License-Identifier: Apache-2.0
// The brief of a piece, as its page draws it.
import { LinkPress } from "firstorder-kit/action";
import { Paragraph } from "firstorder-kit/text";
import type { ReactNode } from "react";

import { turns } from "../../shell/holding.tsx";
import { withKeys } from "../../shell/keys.ts";
import { askOf, brings, type Drawn, focusOf } from "./drawn.ts";

/** The brief: whole, a paragraph each, while it waits to be accepted or once it is unfolded; and otherwise how it opens, with the press that unfolds it. Nothing of a card that has no text. The second paragraph has no key of its words, so that it stays the element that has the focus while somebody writes it anew. */
export function Brief({ port, holding }: Drawn): ReactNode {
  const { brief } = port.piece;
  const [second, ...others] = brief.rest;
  const waits = askOf(port.piece)?.kind === "brief" || port.acts.accept !== undefined;
  if (brief.opens === "") {
    return null;
  }
  if (second === undefined || waits || holding.held.brief) {
    return (
      <>
        <Paragraph id="brief">{brief.opens}</Paragraph>
        {second === undefined ? null : (
          <Paragraph follows={focusOf(holding.held, "brief")}>{second}</Paragraph>
        )}
        {withKeys(others).map(([key, says]) => (
          <Paragraph key={key}>{says}</Paragraph>
        ))}
      </>
    );
  }
  return (
    <Paragraph>
      {brief.opens}{" "}
      <LinkPress text="shut" onPress={turns(holding, { brief: true, ...brings("brief") })}>
        more
      </LinkPress>
    </Paragraph>
  );
}
