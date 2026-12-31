// SPDX-License-Identifier: Apache-2.0
// The quiet line under the bar's places: what is in force for everyone (DS-ATTN-002).
import type { ReactElement, ReactNode } from "react";

import { styled } from "../text/index.ts";

/** The line. It holds its words, a `BarWords`, then the one act that mends what they say, where one does. */
export function BarLine({ children }: { readonly children: ReactNode }): ReactElement {
  return (
    // oxlint-disable-next-line jsx-a11y/prefer-tag-over-role -- the signed boards draw this element with this role, and an element of another name draws otherwise
    <div className="row" role="status">
      {children}
    </div>
  );
}

/** The words of the line. */
export function BarWords({ children }: { readonly children: ReactNode }): ReactElement {
  return <span className={`cell ${styled("s")} note`}>{children}</span>;
}
