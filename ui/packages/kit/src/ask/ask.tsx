// SPDX-License-Identifier: Apache-2.0
// What waits for a person: what is wanted of them, for how long it has waited, one line of why, and a
// press for each answer (DS-ATTN-001).
import type { ReactElement, ReactNode } from "react";

import { Mark } from "../state/index.ts";
import { Fact, Facts, Paragraph, styled } from "../text/index.ts";

/** What waits for the reader, a list. It holds each `Ask`. */
export function Asks({ children }: { readonly children: ReactNode }): ReactElement {
  return <ul className="k-items">{children}</ul>;
}

/** One that waits: what it wants, how long it has waited, its question or its reason, then a `Button` for each answer. */
export function Ask({
  wants,
  waited,
  says,
  children,
}: {
  readonly wants: string;
  readonly waited: string;
  readonly says: string;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <li className="k-item">
      <Mark shape="diamond" tone="person" />
      <div className="k-item-body">
        <div className={styled("m")}>
          <Facts>
            <Fact>
              <b>{wants}</b>
            </Fact>
            <Fact>
              <span className="note">{waited}</span>
            </Fact>
          </Facts>
        </div>
        <Paragraph textStyle="s">{says}</Paragraph>
      </div>
      <div className="k-item-acts">{children}</div>
    </li>
  );
}
