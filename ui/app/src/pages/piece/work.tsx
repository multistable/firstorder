// SPDX-License-Identifier: Apache-2.0
// The work of a piece: what happened, line by line, and the box that a comment is written in.
import { Side, Two } from "firstorder-kit/action";
import { CommentBox } from "firstorder-kit/comment";
import type { CSSProperties, ReactNode } from "react";

import { because, isAway, RefusedAt, takes, writes } from "../../shell/holding.tsx";
import { Activity } from "./activity.tsx";
import { BUTTONS, closingOf, type Drawn, waits } from "./drawn.ts";
import { help, unheld } from "./words.ts";
import { withNow } from "./working/now.ts";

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

/** The comment's box, where the port gives the act. Send is quiet while something else on the page holds the reader's answer. */
function Writes({ port, width, holding }: Drawn): ReactNode {
  const { piece, acts } = port;
  const { comment: write } = acts;
  const { held, sending } = holding;
  const { words } = held;
  const isHeldElsewhere = waits(piece) || closingOf({ port, holding }) !== undefined;
  return write === undefined ? null : (
    <>
      <CommentBox
        piece={piece.key}
        help={help(piece)}
        send={isHeldElsewhere ? "quiet" : "primary"}
        sending={sending.get("comment")?.act}
        off={because(unheld(port, "comment", "comment"))}
        out={isAway(port)}
        size={BUTTONS[width]}
        value={words}
        onChange={writes(holding, (written) => ({ words: written }))}
        onSend={takes(holding, "comment", {
          named: "comment",
          of: "comment",
          send: () => write(words),
          spent: { words: "" },
        })}
      />
      <RefusedAt at="comment" refusal={holding.refusal} />
    </>
  );
}

/** The work, and the comment's box beneath it; nothing where there is neither, as for a guest, who is told of nothing that happened. Its `style` says how it stands in the page, where that is laid out as one screen. */
export function Work({
  port,
  width,
  holding,
  style,
}: Drawn & { readonly style?: CSSProperties }): ReactNode {
  const { piece, acts } = port;
  const happened = withNow(piece.activity, piece.standing);
  return happened.length === 0 && !piece.traced && acts.comment === undefined ? null : (
    <section className="col" style={style} aria-label="The work">
      <Views port={port} width={width} holding={holding} />
      <Activity port={port} width={width} holding={holding} />
      <Writes port={port} width={width} holding={holding} />
    </section>
  );
}
