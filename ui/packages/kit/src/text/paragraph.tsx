// SPDX-License-Identifier: Apache-2.0
// A paragraph of a page, with no margin of its own: what holds it spaces it.
import type { ReactElement, ReactNode } from "react";

import type { Follows } from "./focus.ts";
import { type Style, styled } from "./style.ts";

/**
 * A paragraph, in the style of what is read first where none is given, and `quiet` where it says what is
 * not there yet. An `id` is what a link to it names. One that a press of the reader's brought in, or that
 * stands where an act of theirs took something away, is given what `follows` that, and takes the focus by it.
 */
export function Paragraph({
  textStyle = "m",
  quiet = false,
  id,
  follows,
  children,
}: {
  readonly textStyle?: Style;
  readonly quiet?: boolean;
  readonly id?: string;
  readonly follows?: Follows | undefined;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <p className={`${styled(textStyle)} ${quiet ? "note" : "now"}`} id={id} ref={follows}>
      {children}
    </p>
  );
}
