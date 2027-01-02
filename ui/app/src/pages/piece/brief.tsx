// SPDX-License-Identifier: Apache-2.0
// The brief of a piece, as its page draws it.
import { LinkPress } from "firstorder-kit/action";
import { Paragraph } from "firstorder-kit/text";
import type { ReactNode } from "react";

import { turns } from "../../shell/holding.tsx";
import { withKeys } from "../../shell/keys.ts";
import { askOf, brings, type Drawn, focusOf, namedIn, shownOf } from "./drawn.ts";

/** The brief: whole, a paragraph each, while it waits to be accepted or once it is unfolded; and otherwise how it opens, with the press that unfolds it. Nothing of a card that has no text. The second paragraph has no key of its words, so that it stays the element that has the focus while somebody writes it anew. Before a yes nothing that hides in it goes unsaid: the ask for the yes counts the characters that do not show, and the brief is drawn without them until its reader has them named; a yes that stands in the head has no ask to count them, so there they are named from the start. */
export function Brief({ port, holding }: Drawn): ReactNode {
  const { brief } = port.piece;
  const [second, ...others] = brief.rest;
  const isAsked = askOf(port.piece)?.kind === "brief";
  const waits = isAsked || port.acts.accept !== undefined;
  const drawn = (text: string): ReactNode => {
    if (!waits) {
      return text;
    }
    return isAsked && !holding.held.hidden ? shownOf(text) : namedIn(text);
  };
  if (brief.opens === "") {
    return null;
  }
  if (second === undefined || waits || holding.held.brief) {
    return (
      <>
        <Paragraph id="brief">{drawn(brief.opens)}</Paragraph>
        {second === undefined ? null : (
          <Paragraph follows={focusOf(holding.held, "brief")}>{drawn(second)}</Paragraph>
        )}
        {withKeys(others).map(([key, says]) => (
          <Paragraph key={key}>{drawn(says)}</Paragraph>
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
