// SPDX-License-Identifier: Apache-2.0
// An event of a piece: one line, and when it was at its end.
import type { ReactElement } from "react";

import { Instant, styled } from "../text/index.ts";

/** What an event's line tells: an agent's note, what someone did, or that nothing has happened yet. */
export type Kind = "note" | "act" | "nothing";

/** Returns an event's words as its kind sets them: a note bold and larger, and what has not happened muted. */
function Said({ kind, says }: { readonly kind: Kind; readonly says: string }): ReactElement {
  switch (kind) {
    case "note":
      return (
        <span className={styled("m")}>
          <b>{says}</b>
        </span>
      );
    case "act":
      return <span className={styled("s")}>{says}</span>;
    case "nothing":
      return (
        <span className={styled("s")}>
          <span className="note">{says}</span>
        </span>
      );
  }
}

/** An event's line. Its first cell is a mark's, empty here; its instant is empty where none is known. */
export function Event({
  kind,
  says,
  at = "",
}: {
  readonly kind: Kind;
  readonly says: string;
  readonly at?: string;
}): ReactElement {
  return (
    <div className="k-event">
      <span />
      <Said kind={kind} says={says} />
      <Instant>{at}</Instant>
    </div>
  );
}
