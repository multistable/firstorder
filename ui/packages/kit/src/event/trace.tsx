// SPDX-License-Identifier: Apache-2.0
// The timeline of a piece: its events and its comments, the oldest first.
import type { ReactElement, ReactNode } from "react";

import type { Follows } from "../text/index.ts";

/** Returns what hands the first line of a trace to what gives the focus. */
function first(follows: Follows): Follows {
  return (trace) => {
    follows(trace?.querySelector<HTMLElement>(":scope > *") ?? null);
  };
}

/**
 * A piece's timeline. It holds each `Event` and each `Comment` in its order. One whose earlier lines a press of
 * the reader's brought in is given what `follows` that press, and the first of its lines takes the focus by it.
 */
export function Trace({
  follows,
  children,
}: {
  readonly follows?: Follows | undefined;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <div className="k-trace" ref={follows === undefined ? undefined : first(follows)}>
      {children}
    </div>
  );
}
