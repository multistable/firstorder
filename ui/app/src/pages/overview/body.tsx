// SPDX-License-Identifier: Apache-2.0
// What stands under the bar of Overview, by how the page stands.
import { ButtonLink } from "firstorder-kit/action";
import { Paragraph } from "firstorder-kit/text";
import type { ReactElement } from "react";

import { NeedsYou } from "./asks.tsx";
import type { Drawn } from "./drawn.ts";
import { Projects } from "./projects.tsx";

/** The body of the page. */
export function Body({ port, width, holding }: Drawn): ReactElement {
  const { stands } = port;
  switch (stands.kind) {
    case "reading":
      return <Paragraph quiet>Reading</Paragraph>;
    case "first-day":
      return (
        <div className="col">
          <Paragraph>
            {`Nothing is at work yet: connect a repository, and ${stands.project} can take its first piece.`}
          </Paragraph>
          {stands.connect === undefined ? null : (
            <p className="row">
              <ButtonLink href={stands.connect}>Connect a repository</ButtonLink>
            </p>
          )}
        </div>
      );
    case "today":
      return (
        <>
          {stands.asks.length === 0 ? (
            <Paragraph>Nothing needs you.</Paragraph>
          ) : (
            <NeedsYou asks={stands.asks} port={port} width={width} holding={holding} />
          )}
          <Projects today={stands} width={width} />
        </>
      );
  }
}
