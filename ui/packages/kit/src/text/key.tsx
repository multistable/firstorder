// SPDX-License-Identifier: Apache-2.0
// A piece's key, or the id of a tag, among the words of a sentence.
import type { ReactElement } from "react";

/** A piece's key, or a tag's id, in the mono face: it stands whole, and no line breaks at its hyphen (DS-KIT-009). */
export function PieceKey({ children }: { readonly children: string }): ReactElement {
  return (
    <span className="k-mono-s">
      <span className="k-mono">{children}</span>
    </span>
  );
}
