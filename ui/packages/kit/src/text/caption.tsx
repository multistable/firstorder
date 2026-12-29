// SPDX-License-Identifier: Apache-2.0
// The heading of a section of a page.
import type { ReactElement, ReactNode } from "react";

/** A section's heading, in the type style of captions. */
export function Caption({ children }: { readonly children: ReactNode }): ReactElement {
  return <h2 className="k-caption now">{children}</h2>;
}
