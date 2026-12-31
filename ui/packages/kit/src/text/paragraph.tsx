// SPDX-License-Identifier: Apache-2.0
// A paragraph of a page, with no margin of its own: what holds it spaces it.
import type { ReactElement, ReactNode } from "react";

import { brought } from "./focus.ts";
import { type Style, styled } from "./style.ts";

/**
 * A paragraph, in the style of what is read first where none is given, and `quiet` where it says what is
 * not there yet. An `id` is what a link to it names. One that a press brings in is `broughtIn`, and takes
 * the focus as it comes.
 */
export function Paragraph({
  textStyle = "m",
  quiet = false,
  id,
  broughtIn = false,
  children,
}: {
  readonly textStyle?: Style;
  readonly quiet?: boolean;
  readonly id?: string;
  readonly broughtIn?: boolean;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <p
      className={`${styled(textStyle)} ${quiet ? "note" : "now"}`}
      id={id}
      ref={broughtIn ? brought : undefined}
    >
      {children}
    </p>
  );
}
