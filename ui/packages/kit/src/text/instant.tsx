// SPDX-License-Identifier: Apache-2.0
// When something was, as a line of a page says it at its end.
import type { ReactElement } from "react";

/**
 * An instant, as the page writes it in the organisation's zone: its parts are joined by no-break
 * spaces, so that it stands on one line. It is empty where none is known.
 */
export function Instant({ children }: { readonly children: string }): ReactElement {
  return <span className="k-mono-s note">{children}</span>;
}
