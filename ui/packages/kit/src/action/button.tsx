// SPDX-License-Identifier: Apache-2.0
// A button: an act of a person's, by its look, at the size of a desk or of a phone.
import type { ReactElement, ReactNode } from "react";

import { opensMenu, type Unfolded } from "./opens.ts";

/**
 * How a button looks: the filled one; amber, for the answer that a recommendation names; quiet, for
 * the others; and red, for an act that stops or closes.
 */
export type ButtonLook = "primary" | "person" | "quiet" | "stop";

/** How large a button is: regular, as on a phone, or small, as at a desk. */
export type Size = "regular" | "small";

/** Returns a button's classes: the button, its look and its size where each is not the first, then whether it is held down. */
function classes(look: ButtonLook, size: Size, menu: Unfolded | undefined): string {
  return [
    "k-button",
    ...(look === "primary" ? [] : [`k-button--${look}`]),
    ...(size === "small" ? ["k-button--small"] : []),
    ...(menu === "open" ? ["is-pressed"] : []),
  ].join(" ");
}

/** A button. One that opens a menu under it says so, and stays down while the menu is open. */
export function Button({
  look = "primary",
  size = "regular",
  menu,
  onPress,
  children,
}: {
  readonly look?: ButtonLook;
  readonly size?: Size;
  readonly menu?: Unfolded;
  readonly onPress: () => void;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <button
      className={classes(look, size, menu)}
      type="button"
      {...opensMenu(menu)}
      onClick={onPress}
    >
      {children}
    </button>
  );
}
