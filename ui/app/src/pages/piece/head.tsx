// SPDX-License-Identifier: Apache-2.0
// The head of a piece's page: what holds the piece, its title, the acts that it takes there, and how it
// stands, but where that is said by the very ask that the page draws beneath.
import { Where } from "firstorder-kit/frame";
import { Fact, Facts, Paragraph, PieceKey, Title } from "firstorder-kit/text";
import type { CSSProperties, ReactElement, ReactNode } from "react";

import { Displaced, RefusedAt } from "../../shell/holding.tsx";
import { withKeys } from "../../shell/keys.ts";
import { dated, joined, listed } from "../../shell/when.ts";
import { HeadActs, isGiven } from "./acts/head.tsx";
import { type ActPlace, askOf, type Drawn, focusOf, namedIn, placesOf } from "./drawn.ts";
import { named } from "./words.ts";
import { AtWork } from "./working/at-work.tsx";

/** The title and the acts, at the two ends of one line. */
const APART: CSSProperties = {
  justifyContent: "space-between",
  alignItems: "flex-start",
  flexWrap: "nowrap",
};

/** How the piece stands. Its first words take the focus where they follow an answer, and nothing else is asked. */
function Stands({ port, holding }: Omit<Drawn, "width">): ReactNode {
  const { piece, now, zone } = port;
  const { standing } = piece;
  const follows = askOf(piece) === undefined ? focusOf(holding.held, "next") : undefined;
  switch (standing.kind) {
    case "said":
      return standing.says === undefined ? null : (
        <Paragraph follows={follows}>{standing.says}</Paragraph>
      );
    case "working":
      return <AtWork standing={standing} port={port} />;
    case "waiting":
      return <Paragraph follows={follows}>Waiting</Paragraph>;
    case "paused":
      return withKeys([standing, ...(standing.also ?? [])]).map(([key, { by, at }]) => (
        <Paragraph key={key} follows={follows}>
          <Facts>
            <Fact>{`Paused by ${named(by)}`}</Fact>
            <Fact>{listed([at], now, zone)[0]}</Fact>
          </Facts>
        </Paragraph>
      ));
    case "held":
      return (
        <Paragraph follows={follows}>
          <Facts>
            <Fact>
              {"Held by the tag "}
              <PieceKey>{standing.tag}</PieceKey>
            </Fact>
            <Fact>{named(standing.by)}</Fact>
            <Fact>{listed([standing.at], now, zone)[0]}</Fact>
          </Facts>
        </Paragraph>
      );
    case "taken-over":
      return <Paragraph follows={follows}>Taken over by you</Paragraph>;
    case "answered":
      return (
        <Paragraph follows={follows}>
          {`${joined("Answered", "·")} ${dated(standing.at, zone)}`}
        </Paragraph>
      );
  }
}

/** Returns the places at which a refusal is said by what stands there. The head is none of them for a yes that was refused there while the piece takes none there now: that is told as what became of an act whose place is gone, by its name. */
function saidAt(drawn: Drawn): readonly ActPlace[] {
  const act = drawn.holding.refusal.get("head")?.act;
  const isGone = act === "accept" && !isGiven(drawn, "head", act);
  return placesOf(drawn).filter((at) => at !== "head" || !isGone);
}

/** The head of the page. */
export function Head({ port, width, holding }: Drawn): ReactElement {
  const { key, title, within } = port.piece;
  const places = saidAt({ port, width, holding });
  return (
    <header className="col">
      <Where within={within} piece={key} />
      <div className="row" style={APART}>
        <Title width={width}>{namedIn(title)}</Title>
        <HeadActs port={port} width={width} holding={holding} />
      </div>
      <Stands port={port} holding={holding} />
      {places.includes("head") ? <RefusedAt at="head" refusal={holding.refusal} /> : null}
      <Displaced places={places} holding={holding} />
    </header>
  );
}
