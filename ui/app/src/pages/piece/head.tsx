// SPDX-License-Identifier: Apache-2.0
// The head of a piece's page: where the piece stands, its title, the acts that it takes there, and how
// it stands where nothing waits for the reader.
import { Where } from "firstorder-kit/frame";
import { Fact, Facts, Paragraph, Title } from "firstorder-kit/text";
import type { CSSProperties, ReactElement, ReactNode } from "react";

import { RefusedAt } from "../../shell/holding.tsx";
import { dated, joined, listed } from "../../shell/when.ts";
import { HeadActs } from "./acts/head.tsx";
import type { Drawn } from "./drawn.ts";
import type { PiecePort } from "./port.ts";
import { named } from "./words.ts";
import { AtWork } from "./working/at-work.tsx";

/** The title and the acts, at the two ends of one line. */
const APART: CSSProperties = {
  justifyContent: "space-between",
  alignItems: "flex-start",
  flexWrap: "nowrap",
};

/** The acts, which give no room to a long title. */
const WHOLE: CSSProperties = { flex: "none", flexWrap: "nowrap" };

/** What the head says of a piece that a person holds back, before their name. */
const HELD = { paused: "Paused", quarantined: "Put aside" } as const;

/** How the piece stands, where nothing waits for the reader: what waits for them says it otherwise. */
function Stands({ port }: { readonly port: PiecePort }): ReactNode {
  const { piece, now, zone } = port;
  const { standing } = piece;
  switch (standing.kind) {
    case "question":
    case "brief":
      return null;
    case "working":
      return <AtWork standing={standing} port={port} />;
    case "waiting":
      return <Paragraph>Waiting</Paragraph>;
    case "paused":
    case "quarantined":
      return (
        <Paragraph>
          <Facts>
            <Fact>{`${HELD[standing.kind]} by ${named(standing.by)}`}</Fact>
            <Fact>{listed([standing.at], now, zone)[0]}</Fact>
          </Facts>
        </Paragraph>
      );
    case "taken-over":
      return <Paragraph>Taken over by you</Paragraph>;
    case "answered":
      return <Paragraph>{`${joined("Answered", "·")} ${dated(standing.at, zone)}`}</Paragraph>;
  }
}

/** The head of the page. */
export function Head({ port, width, holding }: Drawn): ReactElement {
  const { key, title, within } = port.piece;
  return (
    <header className="col">
      <Where within={within} piece={key} />
      <div className="row" style={APART}>
        <Title width={width}>{title}</Title>
        <div className="row" style={WHOLE}>
          <HeadActs port={port} width={width} holding={holding} />
        </div>
      </div>
      <Stands port={port} />
      <RefusedAt at="head" refusal={holding.refusal} />
    </header>
  );
}
