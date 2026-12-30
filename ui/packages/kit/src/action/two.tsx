// SPDX-License-Identifier: Apache-2.0
// A control of two: two ways of one view, one of them pressed (DS-KIT-011).
import type { ReactElement, ReactNode } from "react";

/** The tick of the pressed side: the mark of a press, and of no state. */
const TICK = (
  <svg className="k-mark k-tone-settled k-mark--small" viewBox="0 0 16 16" aria-hidden="true">
    <path className="s" d="M2.5 8.5 L6.2 12 L13.5 4" />
  </svg>
);

/** A control of two, named for a screen reader. It holds two `Side`s. */
export function Two({
  label,
  children,
}: {
  readonly label: string;
  readonly children: ReactNode;
}): ReactElement {
  return (
    // oxlint-disable-next-line jsx-a11y/prefer-tag-over-role -- the signed boards draw this element with this role, and an element of another name draws otherwise
    <span className="k-two" role="group" aria-label={label}>
      {children}
    </span>
  );
}

/** A side of a control of two: the pressed one, filled and with a tick, or the other, open. */
export function Side({
  stands,
  onPress,
  children,
}: {
  readonly stands: "pressed" | "open";
  readonly onPress: () => void;
  readonly children: ReactNode;
}): ReactElement {
  const pressed = stands === "pressed";
  return (
    <button className="k-two-side" type="button" aria-pressed={pressed} onClick={onPress}>
      {pressed ? TICK : null}
      {children}
    </button>
  );
}
