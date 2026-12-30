// SPDX-License-Identifier: Apache-2.0
// The timeline of a piece: its events and its comments, the oldest first.
import type { ReactElement, ReactNode } from "react";

import { brought } from "../text/index.ts";

/** Puts the focus on the first line of a trace. */
function first(trace: HTMLElement | null): void {
  brought(trace?.querySelector<HTMLElement>(":scope > *") ?? null);
}

/**
 * A piece's timeline. It holds each `Event` and each `Comment` in its order. It is `broughtIn` once a
 * press brings in its earlier lines, the first of which then takes the focus.
 */
export function Trace({
  broughtIn = false,
  children,
}: {
  readonly broughtIn?: boolean;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <div className="k-trace" ref={broughtIn ? first : undefined}>
      {children}
    </div>
  );
}
