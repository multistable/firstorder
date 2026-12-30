// SPDX-License-Identifier: Apache-2.0
// The timeline of a piece: its events and its comments, the oldest first.
import type { ReactElement, ReactNode } from "react";

/** A piece's timeline. It holds each `Event` and each `Comment` in its order. */
export function Trace({ children }: { readonly children: ReactNode }): ReactElement {
  return <div className="k-trace">{children}</div>;
}
