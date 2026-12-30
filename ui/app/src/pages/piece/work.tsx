// SPDX-License-Identifier: Apache-2.0
// The work of a piece: what happened, line by line, and the box that a comment is written in.
import { LinkPress, Side, Two } from "firstorder-kit/action";
import { Comment, CommentBox } from "firstorder-kit/comment";
import { Event, Trace } from "firstorder-kit/event";
import type { ReactElement, ReactNode } from "react";

import { initials } from "../../shell/frame.tsx";
import { RefusedAt, takes, turns, writes } from "../../shell/holding.tsx";
import { listed } from "../../shell/when.ts";
import { BUTTONS, type Drawn, waits } from "./drawn.ts";
import type { Entry } from "./port.ts";
import { heading, help, line, reached, type Words } from "./words.ts";

/** How many of the last entries a phone draws at first. */
const LAST = 3;

/** Does nothing: Activity already stands, and no signed board draws what Trace opens. */
function stay(): void {
  // each board draws Activity, pressed
}

/** An entry, with its instant as the page says it. */
interface Dated<One extends Entry> {
  readonly entry: One;
  readonly at: string | undefined;
  readonly zone: string;
}

/** What someone wrote: a person's words under their initials, and an agent's under none. */
function Wrote({ entry, at, zone }: Dated<Words>): ReactElement {
  const { by, says } = entry;
  const reaches = reached(entry, zone);
  return (
    <Comment
      {...(by.kind === "person" ? { initials: initials(by.name) } : {})}
      head={heading(entry)}
      at={at ?? ""}
      {...(reaches === undefined ? {} : { reached: reaches })}
    >
      {says}
    </Comment>
  );
}

/** An entry: a line, or what someone wrote. */
function Entered({ entry, at, zone }: Dated<Entry>): ReactElement {
  switch (entry.kind) {
    case "asked":
    case "answered":
    case "comment":
      return <Wrote entry={entry} at={at} zone={zone} />;
    case "note":
    case "created":
    case "unstarted":
    case "paused":
    case "taken-over":
    case "saved":
    case "quarantined": {
      const { kind, says } = line(entry);
      return at === undefined ? (
        <Event kind={kind} says={says} />
      ) : (
        <Event kind={kind} says={says} at={at} />
      );
    }
  }
}

/** What happened, the oldest first. The press earlier brings in what a phone leaves out; past that no signed board draws what it opens. */
function Activity({ port, size, holding }: Drawn): ReactElement {
  const { piece, now, zone } = port;
  const entries =
    size === "phone" && !holding.held.earlier ? piece.activity.slice(-LAST) : piece.activity;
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
      <Trace>
        {entries.map((entry, at) => (
          <Entered key={JSON.stringify(entry)} entry={entry} at={instants[at]} zone={zone} />
        ))}
      </Trace>
    </div>
  );
}

/** The control of Activity and Trace, where the work can be read as a trace. */
function Views({ port, size }: Drawn): ReactNode {
  return port.piece.traced ? (
    <div className={size === "desk" ? "head" : "col"}>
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
export function Work({ port, size, holding }: Drawn): ReactElement {
  const { piece, acts } = port;
  const { words, closing } = holding.held;
  return (
    <section className="col" aria-label="The work">
      <Views port={port} size={size} holding={holding} />
      <Activity port={port} size={size} holding={holding} />
      <CommentBox
        piece={piece.key}
        help={help(piece.standing)}
        send={waits(piece.standing) || closing ? "quiet" : "primary"}
        size={BUTTONS[size]}
        value={words}
        onChange={writes(holding, (written) => ({ words: written }))}
        onSend={takes(holding, "comment", () => acts.comment(words), { words: "" })}
      />
      <RefusedAt at="comment" refusal={holding.refusal} />
    </section>
  );
}
