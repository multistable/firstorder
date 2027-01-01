// SPDX-License-Identifier: Apache-2.0
// A link, which goes somewhere, and the press that is drawn as one: it opens or brings something in
// where it stands, so it is a button (DS-KIT-008).
import type { ReactElement, ReactNode } from "react";

import { type Style, styled } from "../text/index.ts";
import { opensMenu, type Unfolded, unfoldsText } from "./opens.ts";

/** Returns the classes of a link: in a type style of its own, or in its sentence's where none is given. */
function classes(textStyle: Style | undefined): string {
  return textStyle === undefined ? "k-link" : `k-link ${styled(textStyle)}`;
}

/** A link to an address; or its words alone, in the style of what they stand in, where the page that it would lead to is not there to open. */
export function LinkTo({
  href,
  textStyle,
  children,
}: {
  readonly href: string | undefined;
  readonly textStyle?: Style;
  readonly children: ReactNode;
}): ReactNode {
  return href === undefined ? (
    children
  ) : (
    <a className={classes(textStyle)} href={href}>
      {children}
    </a>
  );
}

/** A line of its own that holds a link, in the smaller style: where else a page leads, under its act. */
export function LinkLine({ children }: { readonly children: ReactNode }): ReactElement {
  return <div className={styled("s")}>{children}</div>;
}

/** What a press drawn as a link opens, if anything: a menu under it, or the text beside it, never both. */
type Opening =
  | { readonly menu?: Unfolded; readonly text?: never }
  | { readonly menu?: never; readonly text?: Unfolded };

/** A press drawn as a link, which acts where it stands. One that holds a mark alone takes a `label`, which a screen reader says. */
export function LinkPress({
  textStyle,
  menu,
  text,
  label,
  onPress,
  children,
}: Opening & {
  readonly textStyle?: Style;
  readonly label?: string;
  readonly onPress: () => void;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <button
      className={classes(textStyle)}
      type="button"
      {...opensMenu(menu)}
      {...unfoldsText(text)}
      aria-label={label}
      onClick={onPress}
    >
      {children}
    </button>
  );
}
