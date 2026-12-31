// SPDX-License-Identifier: Apache-2.0
// A button: an act of a person's, by its look, at the size of a desk or of a phone; and a link that is
// drawn as one.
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
function classes(look: ButtonLook, size: Size, menu?: Unfolded): string {
  return [
    "k-button",
    ...(look === "primary" ? [] : [`k-button--${look}`]),
    ...(size === "small" ? ["k-button--small"] : []),
    ...(menu === "open" ? ["is-pressed"] : []),
  ].join(" ");
}

/**
 * A button. One that opens a menu under it says so, and stays down while the menu is open. One whose act
 * cannot be sent, since the server is `out` of reach, is quiet whatever its look, hatched, and takes no
 * press (DS-COND-001).
 */
export function Button({
  look = "primary",
  size = "regular",
  menu,
  out = false,
  onPress,
  children,
}: {
  readonly look?: ButtonLook;
  readonly size?: Size;
  readonly menu?: Unfolded;
  readonly out?: boolean;
  readonly onPress: () => void;
  readonly children: ReactNode;
}): ReactElement {
  const button = (
    <button
      className={classes(out ? "quiet" : look, size, menu)}
      type="button"
      disabled={out}
      {...opensMenu(menu)}
      onClick={out ? undefined : onPress}
    >
      {children}
    </button>
  );
  return out ? <span className="k-out">{button}</span> : button;
}

/** A link drawn as the filled button: a page's one act, which is taken on the page that it leads to. */
export function ButtonLink({
  href,
  size = "regular",
  children,
}: {
  readonly href: string;
  readonly size?: Size;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <a className={classes("primary", size)} href={href}>
      {children}
    </a>
  );
}
