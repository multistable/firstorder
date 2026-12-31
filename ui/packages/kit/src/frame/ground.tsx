// SPDX-License-Identifier: Apache-2.0
// The ground that every page is drawn on, whether a bar stands on it or not.
import type { ReactElement, ReactNode } from "react";

import type { Width } from "../text/index.ts";

/** The ground, in the theme and at the width given. `lit` says that something on it waits for its reader. */
export function Ground({
  theme,
  width,
  lit,
  children,
}: {
  readonly theme: "light" | "dark";
  readonly width: Width;
  readonly lit: boolean;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <div className="k-board" data-theme={theme} data-size={width} data-lit={lit ? "yes" : "no"}>
      {children}
    </div>
  );
}
