// SPDX-License-Identifier: Apache-2.0
// An event of a piece: one line, and when it was at its end.
import type { ReactElement } from "react";

import { Lamp } from "../live/index.ts";
import { Instant, styled } from "../text/index.ts";

/** What an event's line tells: an agent's note, what the agent does now, what someone did, or that nothing has happened yet. */
export type Kind =
  | "note"
  /** For an agent whose lamp `isLit` says is lit, and for no other: the line draws the lamp, and judges nothing. */
  | "running"
  | "act"
  | "nothing";

/** Returns an event's words as its kind sets them: an agent's bold and larger, and what has not happened muted. */
function Said({ kind, says }: { readonly kind: Kind; readonly says: string }): ReactElement {
  switch (kind) {
    case "note":
    case "running":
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

/** An event's line. Its first cell holds the lamp where the kind is `running`, which its caller gives only where `isLit` says that the lamp is lit, and is empty before any other; its instant is empty where none is known. */
export function Event({
  kind,
  says,
  at = "",
}: {
  readonly kind: Kind;
  readonly says: string;
  readonly at?: string;
}): ReactElement {
  const running = kind === "running";
  return (
    <div className={running ? "k-event k-event--running" : "k-event"}>
      {running ? <Lamp /> : <span />}
      <Said kind={kind} says={says} />
      <Instant>{at}</Instant>
    </div>
  );
}
