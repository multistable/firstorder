// SPDX-License-Identifier: Apache-2.0
// One thing that happened to a piece, as its page draws it: a line, or what someone wrote.
import { Comment } from "firstorder-kit/comment";
import { Event } from "firstorder-kit/event";
import type { ReactElement } from "react";

import { initials } from "../../shell/frame.tsx";
import type { Entry } from "./port.ts";
import { heading, line, reached, type Words } from "./words.ts";
import type { Now } from "./working/now.ts";

/** An entry, or what the agent does now, with its instant as the page says it. */
interface Dated<One extends Entry | Now> {
  readonly entry: One;
  readonly at: string | undefined;
  readonly zone: string;
}

/** What someone wrote: a person's words under their initials, and under none those of an agent, or of a person whom nobody named. */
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

/** An entry: a line, or what someone wrote; or the line of what the agent does now. */
export function Entered({ entry, at, zone }: Dated<Entry | Now>): ReactElement {
  switch (entry.kind) {
    case "now":
      return <Event kind="running" says={entry.says} at={at ?? ""} />;
    case "asked":
    case "answered":
    case "comment":
      return <Wrote entry={entry} at={at} zone={zone} />;
    case "note":
    case "created":
    case "unstarted":
    case "paused":
    case "taken-over":
    case "saved": {
      const { kind, says } = line(entry);
      return at === undefined ? (
        <Event kind={kind} says={says} />
      ) : (
        <Event kind={kind} says={says} at={at} />
      );
    }
  }
}
