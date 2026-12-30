// SPDX-License-Identifier: Apache-2.0
// A comment: who wrote it, when, its words, and whether they reached the agent.
import type { ReactElement, ReactNode } from "react";

import { Who } from "../person/index.ts";
import { Instant, Paragraph } from "../text/index.ts";

/**
 * A comment. Its head says who wrote it and to whom; the writer's initials are left out where an
 * agent wrote it, and `reached` where nothing is to be said of its reaching the agent.
 */
export function Comment({
  initials,
  head,
  at,
  reached,
  children,
}: {
  readonly initials?: string;
  readonly head: string;
  readonly at: string;
  readonly reached?: string;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <article className="k-comment">
      {initials === undefined ? <Who /> : <Who initials={initials} />}
      <div className="col">
        <div className="k-comment-head">
          <span className="k-text-s">
            <b>{head}</b>
          </span>
          <Instant>{at}</Instant>
        </div>
        <Paragraph>{children}</Paragraph>
        {reached === undefined ? null : (
          <span className="k-text-s k-comment-reaches">{reached}</span>
        )}
      </div>
    </article>
  );
}
