// SPDX-License-Identifier: Apache-2.0
// Where a page stands: what holds the piece, from the widest in, and the piece's key.
import { Fragment, type ReactElement } from "react";

import { LinkTo } from "../action/index.ts";
import { Paragraph } from "../text/index.ts";

/** What holds a piece: a project, or a plan of it, by its name, with its address where it has a page to lead to. */
export interface Within {
  readonly name: string;
  readonly href?: string | undefined;
}

/** Where a piece's page stands: each thing that holds it, which is a link where it has an address, then the piece's key, which is no link. */
export function Where({
  within,
  piece,
}: {
  readonly within: readonly Within[];
  readonly piece: string;
}): ReactElement {
  return (
    <nav aria-label="Where it stands">
      <Paragraph textStyle="s">
        {within.map(({ name, href }) => (
          <Fragment key={href ?? name}>
            <LinkTo href={href}>{name}</LinkTo>
            <span className="note" aria-hidden="true">
              {" › "}
            </span>
          </Fragment>
        ))}
        <span className="k-mono-key">
          <span className="k-mono">{piece}</span>
        </span>
      </Paragraph>
    </nav>
  );
}
