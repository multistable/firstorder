// SPDX-License-Identifier: Apache-2.0
// The key of the keyboard that does what its press does. A phone has none, and the sheet hides it there.
import type { ReactElement } from "react";

/** A key, or keys pressed together, as the reader's keyboard names them. */
export function KeyCap({ children }: { readonly children: string }): ReactElement {
  return <kbd className="k-kbd">{children}</kbd>;
}
