// SPDX-License-Identifier: Apache-2.0
// A paragraph of a page, with no margin of its own: what holds it spaces it.
import type { ReactElement, ReactNode } from "react";

import { type Follows, givenFocus } from "./focus.ts";
import { type Style, styled } from "./style.ts";

/**
 * A paragraph, in the style of what is read first where none is given, and `quiet` where it says what is
 * not there yet. An `id` is what a link to it names. One that a press brings in is `broughtIn`, and takes
 * the focus as it comes. One that follows what an act of the reader's took away is given what `follows` that
 * act, and takes the focus where that had it.
 */
export function Paragraph({
  textStyle = "m",
  quiet = false,
  id,
  broughtIn = false,
  follows,
  children,
}: {
  readonly textStyle?: Style;
  readonly quiet?: boolean;
  readonly id?: string;
  readonly broughtIn?: boolean;
  readonly follows?: Follows | undefined;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <p
      className={`${styled(textStyle)} ${quiet ? "note" : "now"}`}
      id={id}
      ref={givenFocus({ broughtIn, follows })}
    >
      {children}
    </p>
  );
}
