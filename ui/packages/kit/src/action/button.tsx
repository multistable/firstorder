// SPDX-License-Identifier: Apache-2.0
// A button: an act of a person's, by its look, at the size of a desk or of a phone; the acts that their
// reader may not take; and a link that is drawn as a button.
import type { CSSProperties, ReactElement, ReactNode } from "react";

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
 * press (DS-COND-001). One whose act its reader may not take is `off`, with the reason beside it, which
 * `Off` holds: quiet too, and pressed by nobody, but not hatched, since the server would answer it.
 */
export function Button({
  look = "primary",
  size = "regular",
  menu,
  out = false,
  off = false,
  onPress,
  children,
}: {
  readonly look?: ButtonLook;
  readonly size?: Size;
  readonly menu?: Unfolded;
  readonly out?: boolean;
  readonly off?: boolean;
  readonly onPress: () => void;
  readonly children: ReactNode;
}): ReactElement {
  const stays = out || off;
  const button = (
    <button
      className={classes(stays ? "quiet" : look, size, menu)}
      type="button"
      disabled={stays}
      {...opensMenu(menu)}
      onClick={stays ? undefined : onPress}
    >
      {children}
    </button>
  );
  return out && !off ? <span className="k-out">{button}</span> : button;
}

/** How acts that are off in one line stand in their head; the line, which stays one; and their reason beneath it, which asks for no room of its own. */
const IN_A_HEAD: CSSProperties = { flex: "none", gap: "var(--space-8)" };
const ONE_LINE: CSSProperties = { flexWrap: "nowrap" };
const BENEATH: CSSProperties = { alignSelf: "stretch", contain: "inline-size" };

/**
 * Acts that their reader may not take, each in its place, with the one reason of them all beneath
 * (DS-KIT-002). It holds each `Button`, which is `off`: one under the other, as the answers of an ask, or
 * `across` in one line, which the reason makes no longer, and which may hold what stands at the line's end.
 */
export function Off({
  why,
  across = false,
  children,
}: {
  readonly why: string;
  readonly across?: boolean;
  readonly children: ReactNode;
}): ReactElement {
  return across ? (
    <div className="k-off" style={IN_A_HEAD}>
      <span className="row" style={ONE_LINE}>
        {children}
      </span>
      <span className="k-off-why" style={BENEATH}>
        {why}
      </span>
    </div>
  ) : (
    <span className="k-off">
      {children}
      <span className="k-off-why">{why}</span>
    </span>
  );
}

/** How the acts of a head stand in one line, which gives no room to a long title. */
const IN_LINE: CSSProperties = { flex: "none", flexWrap: "nowrap" };

/** How as many acts stand over their reason: as far from each other as in their line. */
function over(many: number): CSSProperties {
  return {
    flex: "none",
    display: "grid",
    gridTemplateColumns: `repeat(${String(many)}, max-content)`,
    gap: "var(--space-8) var(--space-12)",
  };
}

/** How the reason stands under them all, which asks for no room of its own here either. */
const UNDER: CSSProperties = { gridColumn: "1 / -1", contain: "inline-size" };

/**
 * The acts of a head, in one line. It holds as `many` elements as it says: each `Button`, and what opens a menu. While
 * acts of it are off for a time alone, as another is on its way, it says `why` beneath them, and looks as `Off` does
 * that stands `across`. But each act stays in the element where it stands at any other time, and is the same element
 * itself: one that has the focus keeps it, and one that opened a step is there to be given it back.
 */
export function ActLine({
  many,
  why,
  children,
}: {
  readonly many: number;
  readonly why: string | undefined;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <div
      className={why === undefined ? "row" : "k-off"}
      style={why === undefined ? IN_LINE : over(many)}
    >
      {children}
      {why === undefined ? null : (
        <span className="k-off-why" style={UNDER}>
          {why}
        </span>
      )}
    </div>
  );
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
