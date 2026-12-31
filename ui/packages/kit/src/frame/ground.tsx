// SPDX-License-Identifier: Apache-2.0
// The ground of a page that stands alone, with no bar over it, since nobody has signed in yet.
import type { ReactElement, ReactNode } from "react";

import type { Width } from "../text/index.ts";

/** The ground, in the theme and at the width given. Nothing on it waits for its reader. */
export function Ground({
  theme,
  width,
  children,
}: {
  readonly theme: "light" | "dark";
  readonly width: Width;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <div className="k-board" data-theme={theme} data-size={width} data-lit="no">
      {children}
    </div>
  );
}
