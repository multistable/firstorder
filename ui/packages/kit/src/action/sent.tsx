// SPDX-License-Identifier: Apache-2.0
// An act on its way: between its press and the server's answer it is neither done nor refused, and this
// mark stands in the place of its presses and says so (DS-KIT-007).
import type { ReactElement } from "react";

import { Mark } from "../state/index.ts";
import { focused } from "../text/index.ts";

/**
 * Keeps the place of the keyboard. The press that had the focus is gone from the page as the mark comes, so
 * the focus goes to what held that press, and is there still when the presses come back. Where something else
 * has it by then, as a field that the reader writes in, it stays there.
 */
function keeps(mark: HTMLElement | null): void {
  const held = mark?.parentElement;
  const at = mark?.ownerDocument.activeElement;
  if (held && (!at || at === held.ownerDocument.body)) {
    focused(held, { preventScroll: true });
  }
}

/** The mark of an act on its way, by the act's name in small letters. A screen reader says it as it comes. */
export function Sent({ act }: { readonly act: string }): ReactElement {
  return (
    // oxlint-disable-next-line jsx-a11y/prefer-tag-over-role -- the signed board draws it so, and an `output` is what a form works out
    <span className="k-sent" role="status" ref={keeps}>
      <Mark shape="dots" tone="quiet" size="small" />
      <span className="k-mono-s">{`${act}\u00A0· sending`}</span>
    </span>
  );
}
