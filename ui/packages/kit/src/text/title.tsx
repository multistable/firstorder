// SPDX-License-Identifier: Apache-2.0
// A page's title: the one heading at its head, in the display face, smaller on a phone; and that of a
// page that stands alone, of one size on both.
import type { CSSProperties, ReactElement, ReactNode } from "react";

import type { Width } from "./width.ts";

/** A title gives way to the presses at its side, and wraps. */
const NARROWS: CSSProperties = { minWidth: 0 };

/** The title of a page, at a desk's width or a phone's. */
export function Title({
  width,
  children,
}: {
  readonly width: Width;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <h1 className={`${width === "desk" ? "k-display-l" : "k-display-m"} now`} style={NARROWS}>
      {children}
    </h1>
  );
}

/** The title of a page that stands alone, with no bar over it. */
export function LoneTitle({ children }: { readonly children: ReactNode }): ReactElement {
  return <h1 className="k-display-m now">{children}</h1>;
}
