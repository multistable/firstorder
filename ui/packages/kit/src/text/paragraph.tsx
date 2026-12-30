// SPDX-License-Identifier: Apache-2.0
// A paragraph of a page, with no margin of its own: what holds it spaces it.
import type { ReactElement, ReactNode } from "react";

import { type Style, styled } from "./style.ts";

/** A paragraph, in the style of what is read first where none is given. An `id` is what a link to it names. */
export function Paragraph({
  textStyle = "m",
  id,
  children,
}: {
  readonly textStyle?: Style;
  readonly id?: string;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <p className={`${styled(textStyle)} now`} id={id}>
      {children}
    </p>
  );
}
