// SPDX-License-Identifier: Apache-2.0
// The line beside a field that says what becomes of what is written in it.
import type { ReactElement } from "react";

/** A field's help, which takes the room that its row leaves, empty where there is nothing to say. */
export function Help({ children }: { readonly children: string }): ReactElement {
  return <span className="k-field-help cell">{children}</span>;
}
