// SPDX-License-Identifier: Apache-2.0
// The second step of an act that destroys: what it will do, said before it is confirmed (DS-KIT-006).
import type { ReactElement, ReactNode } from "react";

import { brought, focused, Paragraph } from "../text/index.ts";

/**
 * Puts the focus on a step as it opens, and returns what gives it back as the step goes: to what had it
 * before, the press that opened the step; or to what holds the step, where that press is gone, as once the
 * page was laid out anew for another width. A focus that has left the step since stays where it is.
 */
function enter(step: HTMLElement | null): (() => void) | undefined {
  if (step === null) {
    return undefined;
  }
  const { ownerDocument: page } = step;
  const opener = page.activeElement;
  focused(step);
  return () => {
    if (step.contains(page.activeElement)) {
      if (opener instanceof HTMLElement && opener !== page.body && opener.isConnected) {
        opener.focus();
      } else {
        brought(step.parentElement);
      }
    }
  };
}

/**
 * An act previewed, named for a screen reader by the act: what it will do, then what it asks, then its
 * `PreviewActs`. It takes the focus as it opens, and gives it back as it goes.
 */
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
    <div ref={enter} className="k-preview" role="group" aria-label={act}>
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
