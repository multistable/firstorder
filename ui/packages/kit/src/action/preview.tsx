// SPDX-License-Identifier: Apache-2.0
// The second step of an act that destroys: what it will do, said before it is confirmed (DS-KIT-006).
import type { ReactElement, ReactNode } from "react";

import { Paragraph } from "../text/index.ts";

/** An act previewed, named for a screen reader by the act: what it will do, then what it asks, then its `PreviewActs`. */
export function Preview({
  act,
  says,
  children,
}: {
  readonly act: string;
  readonly says: string;
  readonly children: ReactNode;
}): ReactElement {
  return (
    // oxlint-disable-next-line jsx-a11y/prefer-tag-over-role -- the signed boards draw this element with this role, and an element of another name draws otherwise
    <div className="k-preview" role="group" aria-label={act}>
      <Paragraph>
        <b>{says}</b>
      </Paragraph>
      {children}
    </div>
  );
}

/** The buttons of an act previewed: the act itself, then the way back. */
export function PreviewActs({ children }: { readonly children: ReactNode }): ReactElement {
  return <div className="k-preview-acts">{children}</div>;
}
