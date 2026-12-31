// SPDX-License-Identifier: Apache-2.0
// A code that a person compares with one that they see elsewhere.
import type { ReactElement } from "react";

/** The code, large and in the mono face, so that each letter and digit of it is told from another. */
export function ComparedCode({ code }: { readonly code: string }): ReactElement {
  return <p className="k-mono-title now">{code}</p>;
}
