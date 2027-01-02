// SPDX-License-Identifier: Apache-2.0
// What stands under the bar of Overview, by how the page stands.
import { ButtonLink } from "firstorder-kit/action";
import { Paragraph } from "firstorder-kit/text";
import type { ReactElement, ReactNode } from "react";

import { isAway } from "../../shell/holding.tsx";
import { NeedsYou } from "./asks.tsx";
import { type Drawn, waits } from "./drawn.ts";
import type { Stands } from "./port.ts";
import { Projects } from "./projects.tsx";

/** The first day, with what begins the work where the reader may do that. */
function FirstDay({
  connect,
}: Pick<Extract<Stands, { readonly kind: "first-day" }>, "connect">): ReactElement {
  return (
    <div className="col">
      <Paragraph>
        {connect === undefined
          ? "Nothing is at work yet."
          : `Nothing is at work yet: connect a repository, and ${connect.project} can take its first piece.`}
      </Paragraph>
      {connect === undefined ? null : (
        <p className="row">
          <ButtonLink href={connect.at}>Connect a repository</ButtonLink>
        </p>
      )}
    </div>
  );
}

/** What needs the reader, or that nothing does, which is said only where that is so: not where something waits that the page has no words of. */
function Needs({
  asks,
  ...drawn
}: Drawn & Pick<Extract<Stands, { readonly kind: "today" }>, "asks">): ReactNode {
  if (asks.length > 0) {
    return <NeedsYou asks={asks} {...drawn} />;
  }
  return waits(drawn.port) ? null : (
    <Paragraph follows={drawn.holding.held.next?.follows}>Nothing needs you.</Paragraph>
  );
}

/** The body of the page. Where the server was out of reach from the first there is nothing to draw, and the line under the bar says so. */
export function Body(drawn: Drawn): ReactNode {
  const { stands } = drawn.port;
  switch (stands.kind) {
    case "reading":
      return isAway(drawn.port) ? null : <Paragraph quiet>Reading</Paragraph>;
    case "first-day":
      return <FirstDay {...stands} />;
    case "today":
      return (
        <>
          <Needs asks={stands.asks} {...drawn} />
          {stands.projects.length === 0 ? null : <Projects today={stands} width={drawn.width} />}
        </>
      );
  }
}
