// SPDX-License-Identifier: Apache-2.0
// A run of facts, which breaks between its facts: each carries the separator before it, and the sheet
// clips the one that opens a line, so that a line never begins or ends with a separator.
import type { ReactElement, ReactNode } from "react";

/** A run of facts, each a `Fact`. */
export function Facts({ children }: { readonly children: ReactNode }): ReactElement {
  return (
    <span data-facts="">
      <span>{children}</span>
    </span>
  );
}

/** A fact of a run, with the separator before it, which assistive technology does not read. */
export function Fact({ children }: { readonly children: ReactNode }): ReactElement {
  return (
    <span>
      <span data-sep="" aria-hidden="true">
        ·
      </span>
      <span>{children}</span>
    </span>
  );
}
