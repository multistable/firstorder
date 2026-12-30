// SPDX-License-Identifier: Apache-2.0
// One thing that happened to a piece, as its page draws it: a line, or what someone wrote.
import { Comment } from "firstorder-kit/comment";
import { Event } from "firstorder-kit/event";
import type { ReactElement } from "react";

import { initials } from "../../shell/frame.tsx";
import type { Entry } from "./port.ts";
import { heading, line, reached, type Words } from "./words.ts";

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
export function Entered({ entry, at, zone }: Dated<Entry>): ReactElement {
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
