// SPDX-License-Identifier: Apache-2.0
// The work of a piece: what happened, line by line, and the box that a comment is written in.
import { Side, Two } from "firstorder-kit/action";
import { CommentBox } from "firstorder-kit/comment";
import type { CSSProperties, ReactElement, ReactNode } from "react";

import { because, RefusedAt, takes, writes } from "../../shell/holding.tsx";
import { Activity } from "./activity.tsx";
import { BUTTONS, type Drawn, waits } from "./drawn.ts";
import { help, unheld } from "./words.ts";

/** Does nothing: Activity already stands, and no signed board draws what Trace opens. */
function stay(): void {
  // each board draws Activity, pressed
}

/** The control of Activity and Trace, where the work can be read as a trace. */
function Views({ port, width }: Drawn): ReactNode {
  return port.piece.traced ? (
    <div className={width === "desk" ? "head" : "col"}>
      <Two label="The work">
        <Side stands="pressed" onPress={stay}>
          Activity
        </Side>
        <Side stands="open" onPress={stay}>
          Trace
        </Side>
      </Two>
    </div>
  ) : null;
}

/** The work, and the comment's box beneath it. Send is quiet while something else on the page holds the reader's answer. Its `style` says how it stands in the page, where that is laid out as one screen. */
export function Work({
  port,
  width,
  holding,
  style,
}: Drawn & { readonly style?: CSSProperties }): ReactElement {
  const { piece, acts } = port;
  const { held, sending } = holding;
  const { words, closing } = held;
  const comment = { named: "comment", send: () => acts.comment(words), spent: { words: "" } };
  return (
    <section className="col" style={style} aria-label="The work">
      <Views port={port} width={width} holding={holding} />
      <Activity port={port} width={width} holding={holding} />
      <CommentBox
        piece={piece.key}
        help={help(piece.standing)}
        send={waits(piece) || closing ? "quiet" : "primary"}
        sending={sending?.at === "comment" ? sending.act : undefined}
        off={because(unheld(port, "comment", "comment"))}
        size={BUTTONS[width]}
        value={words}
        onChange={writes(holding, (written) => ({ words: written }))}
        onSend={takes(holding, "comment", comment)}
      />
      <RefusedAt at="comment" refusal={holding.refusal} />
    </section>
  );
}
