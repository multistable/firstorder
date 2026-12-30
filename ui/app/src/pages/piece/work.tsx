// SPDX-License-Identifier: Apache-2.0
// The work of a piece: what happened, line by line, and the box that a comment is written in.
import { LinkPress, Side, Two } from "firstorder-kit/action";
import { CommentBox } from "firstorder-kit/comment";
import { Trace } from "firstorder-kit/event";
import type { ReactElement, ReactNode } from "react";

import { RefusedAt, takes, turns, writes } from "../../shell/holding.tsx";
import { withKeys } from "../../shell/keys.ts";
import { listed } from "../../shell/when.ts";
import { BUTTONS, type Drawn, waits } from "./drawn.ts";
import { Entered } from "./entry.tsx";
import { help } from "./words.ts";

/** How many of the last entries a phone draws at first. */
const LAST = 3;

/** Does nothing: Activity already stands, and no signed board draws what Trace opens. */
function stay(): void {
  // each board draws Activity, pressed
}

/** What happened, the oldest first. The press earlier brings in what a phone leaves out; past that no signed board draws what it opens. */
function Activity({ port, width, holding }: Drawn): ReactElement {
  const { piece, now, zone } = port;
  const { earlier } = holding.held;
  const last = width === "phone" ? piece.activity.slice(-LAST) : piece.activity;
  const entries = earlier ? piece.activity : last;
  const instants = listed(
    entries.map((entry) => ("at" in entry ? entry.at : undefined)),
    now,
    zone,
  );
  return (
    <div className="col">
      {piece.earlier || entries.length < piece.activity.length ? (
        <p className="now">
          <LinkPress textStyle="s" onPress={turns(holding, { earlier: true })}>
            earlier
          </LinkPress>
        </p>
      ) : null}
      <Trace broughtIn={entries.length > last.length}>
        {withKeys(entries).map(([key, entry], at) => (
          <Entered key={key} entry={entry} at={instants[at]} zone={zone} />
        ))}
      </Trace>
    </div>
  );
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

/** The work, and the comment's box beneath it. Send is quiet while something else on the page holds the reader's answer. */
export function Work({ port, width, holding }: Drawn): ReactElement {
  const { piece, acts } = port;
  const { words, closing } = holding.held;
  return (
    <section className="col" aria-label="The work">
      <Views port={port} width={width} holding={holding} />
      <Activity port={port} width={width} holding={holding} />
      <CommentBox
        piece={piece.key}
        help={help(piece.standing)}
        send={waits(piece.standing) || closing ? "quiet" : "primary"}
        size={BUTTONS[width]}
        value={words}
        onChange={writes(holding, (written) => ({ words: written }))}
        onSend={takes(holding, "comment", () => acts.comment(words), { words: "" })}
      />
      <RefusedAt at="comment" refusal={holding.refusal} />
    </section>
  );
}
