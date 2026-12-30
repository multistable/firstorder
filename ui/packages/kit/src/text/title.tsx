// SPDX-License-Identifier: Apache-2.0
// A page's title: the one heading at its head, in the display face, smaller on a phone.
import type { CSSProperties, ReactElement, ReactNode } from "react";

/** A title gives way to the presses at its side, and wraps. */
const NARROWS: CSSProperties = { minWidth: 0 };

/** The title of a page, at a desk's size or a phone's. */
export function Title({
  size,
  children,
}: {
  readonly size: "desk" | "phone";
  readonly children: ReactNode;
}): ReactElement {
  return (
    <h1 className={`${size === "desk" ? "k-display-l" : "k-display-m"} now`} style={NARROWS}>
      {children}
    </h1>
  );
}
