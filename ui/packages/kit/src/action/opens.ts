// SPDX-License-Identifier: Apache-2.0
// What a press that opens something where it stands says of itself to a screen reader.

/** Whether what a press opens is open now. */
export type Unfolded = "open" | "shut";

/** The attributes by which a press says that it opens something, and whether that is open. */
export interface Opens {
  readonly "aria-haspopup"?: "menu";
  readonly "aria-expanded"?: boolean;
}

/** Returns what a press says that opens a menu under it, or nothing where it opens none. */
export function opensMenu(menu: Unfolded | undefined): Opens {
  return menu === undefined ? {} : { "aria-haspopup": "menu", "aria-expanded": menu === "open" };
}

/** Returns what a press says that unfolds the text beside it, or nothing where it unfolds none. */
export function unfoldsText(text: Unfolded | undefined): Opens {
  return text === undefined ? {} : { "aria-expanded": text === "open" };
}
