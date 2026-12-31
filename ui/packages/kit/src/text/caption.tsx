// SPDX-License-Identifier: Apache-2.0
// The heading of a section of a page, alone or at the head of the section.
import type { ReactElement, ReactNode } from "react";

import { styled } from "./style.ts";

/** A section's heading, in the type style of captions. */
export function Caption({ children }: { readonly children: ReactNode }): ReactElement {
  return <h2 className="k-caption now">{children}</h2>;
}

/** The head of a section: its caption, and at its line's other end the place of a quiet note, which each signed board draws empty. */
export function SectionHead({ children }: { readonly children: ReactNode }): ReactElement {
  return (
    <div className="head">
      <Caption>{children}</Caption>
      <span className={`${styled("s")} note`} />
    </div>
  );
}
