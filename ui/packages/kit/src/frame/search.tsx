// SPDX-License-Identifier: Apache-2.0
// The press that opens Search: at a desk the kit's field, as a button, with its keys; on a phone a word.
import type { ReactElement } from "react";

import { KeyCap } from "../field/index.ts";
import type { Width } from "../text/index.ts";

/** The press of Search, at a desk or on a phone. */
export function Search({
  width,
  onPress,
}: {
  readonly width: Width;
  readonly onPress: () => void;
}): ReactElement {
  return width === "desk" ? (
    <button className="k-input" type="button" aria-keyshortcuts="Meta+K" onClick={onPress}>
      <span className="note">Search</span>
      <KeyCap>⌘K</KeyCap>
    </button>
  ) : (
    <button className="k-tab" type="button" onClick={onPress}>
      Search
    </button>
  );
}
